//! Salida RTMP en un hilo aparte mediante `ffmpeg` para OBS, MediaMTX,
//! servidores RTMP locales o plataformas de streaming.
//!
//! La app envía fotogramas RGBA8 por un canal acotado; el hilo de RTMP los
//! escribe a la entrada estándar de `ffmpeg`, que codifica H.264 de baja
//! latencia (`ultrafast` + `zerolatency`) con pista de audio silenciosa (para
//! compatibilidad FLV/RTMP) y transmite hacia la URL configurada.

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{RecvTimeoutError, SyncSender, TrySendError, sync_channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// URL RTMP de ejemplo por defecto (servidor local para OBS / MediaMTX).
pub const DEFAULT_RTMP_URL: &str = "rtmp://127.0.0.1:1935/live";
/// Clave de transmisión de ejemplo.
pub const DEFAULT_RTMP_KEY: &str = "visuallab";
/// Bitrate de vídeo por defecto en kbps.
pub const DEFAULT_RTMP_BITRATE_KBPS: u32 = 6000;
/// Fotogramas por segundo por defecto para RTMP.
pub const DEFAULT_RTMP_FPS: u32 = 30;

/// Configuración de una sesión de emisión RTMP.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RtmpConfig {
    /// URL base del servidor RTMP (ej. `rtmp://127.0.0.1:1935/live`).
    pub url: String,
    /// Clave de transmisión opcional (se concatena con `/`).
    pub stream_key: String,
    /// Ancho del lienzo en píxeles.
    pub width: u32,
    /// Alto del lienzo en píxeles.
    pub height: u32,
    /// Fotogramas por segundo objetivo.
    pub fps: u32,
    /// Bitrate de vídeo en kbps (ej. 6000).
    pub bitrate_kbps: u32,
    /// Ruta opcional al ejecutable `ffmpeg` (vacío = autodetección).
    pub ffmpeg_path: String,
}

impl RtmpConfig {
    /// Construye la URL destino completa combinando URL base y clave.
    #[must_use]
    pub fn target_url(&self) -> String {
        let base = self.url.trim().trim_end_matches('/');
        let key = self.stream_key.trim().trim_start_matches('/');
        if key.is_empty() {
            base.to_owned()
        } else {
            format!("{base}/{key}")
        }
    }
}

/// Estado legible de la salida RTMP para la interfaz.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RtmpStatus {
    /// Iniciando `ffmpeg` y conectando al servidor RTMP.
    Starting,
    /// Emitiendo fotogramas hacia el servidor.
    Streaming {
        /// Destino (sin exponer claves largas en la barra de estado).
        endpoint: String,
        /// Fotogramas enviados en la sesión actual.
        frames_sent: u64,
    },
    /// Error al iniciar o durante la transmisión.
    Error(String),
}

/// Fotograma RGBA8 listo para enviar por RTMP.
pub struct RtmpFrame {
    /// Ancho en píxeles.
    pub width: u32,
    /// Alto en píxeles.
    pub height: u32,
    /// Píxeles RGBA8, fila superior primero.
    pub data: Vec<u8>,
}

/// Servicio de emisión RTMP en hilo aparte.
pub struct RtmpService {
    tx: Option<SyncSender<RtmpFrame>>,
    status: Arc<Mutex<RtmpStatus>>,
    handle: Option<JoinHandle<()>>,
    resolution: (u32, u32),
    fps: u32,
}

impl RtmpService {
    /// Arranca la transmisión RTMP con la configuración indicada.
    #[must_use]
    pub fn start(config: RtmpConfig) -> Self {
        let resolution = (config.width, config.height);
        let fps = config.fps.clamp(15, 60);
        let (tx, rx) = sync_channel::<RtmpFrame>(2);
        let status = Arc::new(Mutex::new(RtmpStatus::Starting));
        let status_thread = Arc::clone(&status);

        let handle = std::thread::Builder::new()
            .name("rtmp-send".to_owned())
            .spawn(move || run_rtmp_loop(config, rx, status_thread))
            .ok();

        Self {
            tx: Some(tx),
            status,
            handle,
            resolution,
            fps,
        }
    }

    /// Resolución configurada para esta sesión RTMP.
    #[must_use]
    pub fn resolution(&self) -> (u32, u32) {
        self.resolution
    }

    /// FPS configurados para esta sesión RTMP.
    #[must_use]
    pub fn fps(&self) -> u32 {
        self.fps
    }

    /// Encola un fotograma; si `ffmpeg` va atrasado se descarta sin bloquear la UI.
    pub fn try_send(&self, frame: RtmpFrame) {
        if let Some(tx) = &self.tx {
            match tx.try_send(frame) {
                Ok(()) | Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => {}
            }
        }
    }

    /// Último estado conocido de la transmisión RTMP.
    #[must_use]
    pub fn status(&self) -> RtmpStatus {
        self.status
            .lock()
            .map(|state| state.clone())
            .unwrap_or_else(|_| RtmpStatus::Error("estado RTMP no disponible".to_owned()))
    }
}

impl Drop for RtmpService {
    fn drop(&mut self) {
        drop(self.tx.take());
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// Localiza el ejecutable `ffmpeg` en rutas habituales o en `PATH`.
#[must_use]
pub fn detect_ffmpeg(custom_path: &str) -> Option<PathBuf> {
    let trimmed = custom_path.trim();
    if !trimmed.is_empty() {
        let p = PathBuf::from(trimmed);
        if p.exists() {
            return Some(p);
        }
    }
    if let Ok(env_path) = std::env::var("VISUALLAB_FFMPEG") {
        let p = PathBuf::from(env_path);
        if p.exists() {
            return Some(p);
        }
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        for name in ["ffmpeg.exe", "ffmpeg"] {
            let candidate = dir.join(name);
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    if probe_ffmpeg_binary("ffmpeg") {
        return Some(PathBuf::from("ffmpeg"));
    }
    None
}

fn probe_ffmpeg_binary(program: &str) -> bool {
    let mut cmd = Command::new(program);
    cmd.arg("-version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    hide_console_window(&mut cmd);
    cmd.status().map(|s| s.success()).unwrap_or(false)
}

#[cfg(windows)]
fn hide_console_window(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_console_window(_cmd: &mut Command) {}

/// Construye los argumentos de `ffmpeg` para emitir RGBA por RTMP (H.264 + AAC silencioso).
#[must_use]
pub fn build_ffmpeg_args(config: &RtmpConfig) -> Vec<String> {
    let fps = config.fps.clamp(15, 60);
    let bitrate = config.bitrate_kbps.clamp(800, 25_000);
    let gop = fps * 2;
    let size = format!("{}x{}", config.width.max(2), config.height.max(2));
    let target = config.target_url();
    vec![
        "-hide_banner".to_owned(),
        "-loglevel".to_owned(),
        "error".to_owned(),
        "-re".to_owned(),
        "-f".to_owned(),
        "rawvideo".to_owned(),
        "-pixel_format".to_owned(),
        "rgba".to_owned(),
        "-video_size".to_owned(),
        size,
        "-framerate".to_owned(),
        fps.to_string(),
        "-i".to_owned(),
        "pipe:0".to_owned(),
        "-f".to_owned(),
        "lavfi".to_owned(),
        "-i".to_owned(),
        "anullsrc=channel_layout=stereo:sample_rate=44100".to_owned(),
        "-c:v".to_owned(),
        "libx264".to_owned(),
        "-preset".to_owned(),
        "ultrafast".to_owned(),
        "-tune".to_owned(),
        "zerolatency".to_owned(),
        "-pix_fmt".to_owned(),
        "yuv420p".to_owned(),
        "-b:v".to_owned(),
        format!("{bitrate}k"),
        "-maxrate".to_owned(),
        format!("{bitrate}k"),
        "-bufsize".to_owned(),
        format!("{}k", bitrate * 2),
        "-g".to_owned(),
        gop.to_string(),
        "-c:a".to_owned(),
        "aac".to_owned(),
        "-b:a".to_owned(),
        "128k".to_owned(),
        "-shortest".to_owned(),
        "-f".to_owned(),
        "flv".to_owned(),
        target,
    ]
}

fn run_rtmp_loop(
    config: RtmpConfig,
    rx: std::sync::mpsc::Receiver<RtmpFrame>,
    status: Arc<Mutex<RtmpStatus>>,
) {
    let target = config.target_url();
    if !(target.starts_with("rtmp://") || target.starts_with("rtmps://")) {
        set_status(
            &status,
            RtmpStatus::Error("La URL debe empezar por rtmp:// o rtmps://".to_owned()),
        );
        return;
    }
    let Some(ffmpeg_bin) = detect_ffmpeg(&config.ffmpeg_path) else {
        set_status(
            &status,
            RtmpStatus::Error(
                "No se encontró ffmpeg. Instálalo en PATH o coloca ffmpeg.exe junto a VisualLab.exe."
                    .to_owned(),
            ),
        );
        return;
    };

    let args = build_ffmpeg_args(&config);
    let mut cmd = Command::new(&ffmpeg_bin);
    cmd.args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    hide_console_window(&mut cmd);

    let mut child: Child = match cmd.spawn() {
        Ok(child) => child,
        Err(error) => {
            set_status(
                &status,
                RtmpStatus::Error(format!("No se pudo lanzar ffmpeg: {error}")),
            );
            return;
        }
    };

    // Captura la última línea de error de stderr en un hilo ligero.
    let last_stderr = Arc::new(Mutex::new(String::new()));
    if let Some(stderr) = child.stderr.take() {
        let stderr_store = Arc::clone(&last_stderr);
        let _ = std::thread::Builder::new()
            .name("rtmp-stderr".to_owned())
            .spawn(move || {
                let reader = BufReader::new(stderr);
                for line in reader.lines().map_while(Result::ok) {
                    let trimmed = line.trim();
                    if !trimmed.is_empty()
                        && let Ok(mut guard) = stderr_store.lock()
                    {
                        *guard = trimmed.to_owned();
                    }
                }
            });
    }

    let Some(mut stdin) = child.stdin.take() else {
        let _ = child.kill();
        let _ = child.wait();
        set_status(
            &status,
            RtmpStatus::Error("No se pudo abrir la tubería de entrada de ffmpeg.".to_owned()),
        );
        return;
    };

    let endpoint = config.url.trim().to_owned();
    let expected_len = (config.width as usize) * (config.height as usize) * 4;
    let mut frames_sent: u64 = 0;
    let mut last_update = Instant::now();

    set_status(
        &status,
        RtmpStatus::Streaming {
            endpoint: endpoint.clone(),
            frames_sent: 0,
        },
    );

    loop {
        match rx.recv_timeout(Duration::from_millis(250)) {
            Ok(frame) => {
                if frame.width != config.width
                    || frame.height != config.height
                    || frame.data.len() != expected_len
                {
                    continue;
                }
                if let Err(error) = stdin.write_all(&frame.data) {
                    let detail = last_stderr
                        .lock()
                        .ok()
                        .map(|s| s.clone())
                        .unwrap_or_default();
                    let msg = if detail.is_empty() {
                        format!("Conexión RTMP cerrada: {error}")
                    } else {
                        detail
                    };
                    set_status(&status, RtmpStatus::Error(msg));
                    break;
                }
                frames_sent += 1;
                if last_update.elapsed() >= Duration::from_millis(300) {
                    last_update = Instant::now();
                    set_status(
                        &status,
                        RtmpStatus::Streaming {
                            endpoint: endpoint.clone(),
                            frames_sent,
                        },
                    );
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                if let Ok(Some(exit)) = child.try_wait() {
                    let detail = last_stderr
                        .lock()
                        .ok()
                        .map(|s| s.clone())
                        .unwrap_or_default();
                    let msg = if detail.is_empty() {
                        format!("ffmpeg terminó con código {exit}")
                    } else {
                        detail
                    };
                    set_status(&status, RtmpStatus::Error(msg));
                    break;
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    drop(stdin);
    let _ = child.kill();
    let _ = child.wait();
}

fn set_status(status: &Arc<Mutex<RtmpStatus>>, next: RtmpStatus) {
    if let Ok(mut guard) = status.lock() {
        *guard = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_url_combines_base_and_key_cleanly() {
        let cfg = RtmpConfig {
            url: "rtmp://127.0.0.1:1935/live/".to_owned(),
            stream_key: "/visuallab".to_owned(),
            width: 1280,
            height: 720,
            fps: 30,
            bitrate_kbps: 6000,
            ffmpeg_path: String::new(),
        };
        assert_eq!(cfg.target_url(), "rtmp://127.0.0.1:1935/live/visuallab");
    }

    #[test]
    fn target_url_without_key_keeps_base() {
        let cfg = RtmpConfig {
            url: "rtmp://localhost/app/stream".to_owned(),
            stream_key: "   ".to_owned(),
            width: 1280,
            height: 720,
            fps: 30,
            bitrate_kbps: 6000,
            ffmpeg_path: String::new(),
        };
        assert_eq!(cfg.target_url(), "rtmp://localhost/app/stream");
    }

    #[test]
    fn ffmpeg_args_contain_size_fps_and_flv_target() {
        let cfg = RtmpConfig {
            url: "rtmp://127.0.0.1:1935/live".to_owned(),
            stream_key: "test".to_owned(),
            width: 1920,
            height: 1080,
            fps: 60,
            bitrate_kbps: 8000,
            ffmpeg_path: String::new(),
        };
        let args = build_ffmpeg_args(&cfg);
        assert!(args.contains(&"1920x1080".to_owned()));
        assert!(args.contains(&"60".to_owned()));
        assert!(args.contains(&"8000k".to_owned()));
        assert_eq!(
            args.last().map(String::as_str),
            Some("rtmp://127.0.0.1:1935/live/test")
        );
    }
}
