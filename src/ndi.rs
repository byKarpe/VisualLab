//! Salida NDI en un hilo aparte para no bloquear la interfaz.
//!
//! La app envía el último fotograma RGBA listo (leído de la GPU) por un canal
//! acotado; el hilo de NDI lo publica como fuente en la red local. Si el
//! runtime NDI no está instalado, el estado queda en [`NdiStatus::Error`] y la
//! app sigue funcionando como preview local.

use crate::i18n::t;
use grafton_ndi::{
    FrameRate, Ndi, PixelFormat, Runtime, RuntimeOptions, Sender, SenderOptions, VideoFrame,
};
use std::path::PathBuf;
use std::sync::mpsc::{RecvTimeoutError, SyncSender, TrySendError, sync_channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Nombre de la fuente que verá Resolume Arena en la red.
pub const SOURCE_NAME: &str = "Visual Lab (PC)";
/// Fotogramas por segundo a los que se publica la fuente.
pub const NDI_FPS: u32 = 30;

/// Estado legible de la salida NDI para la interfaz.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NdiStatus {
    /// El hilo está cargando el runtime y creando la fuente.
    Starting,
    /// La fuente está publicada en la red.
    Running {
        /// Nombre de la fuente.
        source: String,
        /// Número de receptores conectados (Resolume, Studio Monitor...).
        connections: u32,
    },
    /// No se pudo iniciar o falló durante el envío.
    Error(String),
}

/// Fotograma RGBA (sin relleno entre filas) listo para publicar.
pub struct NdiFrame {
    /// Ancho en píxeles.
    pub width: u32,
    /// Alto en píxeles.
    pub height: u32,
    /// Píxeles RGBA8, fila superior primero.
    pub data: Vec<u8>,
}

/// Hilo de envío NDI con su canal de entrada.
pub struct NdiService {
    tx: Option<SyncSender<NdiFrame>>,
    status: Arc<Mutex<NdiStatus>>,
    handle: Option<JoinHandle<()>>,
}

impl NdiService {
    /// Arranca el hilo de NDI con el nombre de fuente indicado.
    #[must_use]
    pub fn start(source: &str) -> Self {
        let (tx, rx) = sync_channel::<NdiFrame>(2);
        let status = Arc::new(Mutex::new(NdiStatus::Starting));
        let status_thread = Arc::clone(&status);
        let source_name = source.to_owned();
        let handle = std::thread::Builder::new()
            .name(t("ndi-send").to_owned())
            .spawn(move || match open_sender(&source_name) {
                Ok((_ndi, sender)) => {
                    if let Ok(mut state) = status_thread.lock() {
                        *state = NdiStatus::Running {
                            source: source_name.clone(),
                            connections: 0,
                        };
                    }
                    let mut last_check = Instant::now();
                    loop {
                        match rx.recv_timeout(Duration::from_millis(250)) {
                            Ok(frame) => {
                                if let Err(error) = send_frame(&sender, frame)
                                    && let Ok(mut state) = status_thread.lock()
                                {
                                    *state = NdiStatus::Error(error);
                                }
                            }
                            Err(RecvTimeoutError::Timeout) => {}
                            Err(RecvTimeoutError::Disconnected) => break,
                        }
                        if last_check.elapsed() >= Duration::from_millis(500) {
                            last_check = Instant::now();
                            let connections = sender.connection_count().unwrap_or(0);
                            if let Ok(mut state) = status_thread.lock()
                                && let NdiStatus::Running {
                                    connections: current,
                                    ..
                                } = &mut *state
                            {
                                *current = connections;
                            }
                        }
                    }
                }
                Err(error) => {
                    if let Ok(mut state) = status_thread.lock() {
                        *state = NdiStatus::Error(error);
                    }
                }
            })
            .ok();
        Self {
            tx: Some(tx),
            status,
            handle,
        }
    }

    /// Encola un fotograma; si el hilo va atrasado se descarta el más viejo.
    pub fn try_send(&self, frame: NdiFrame) {
        if let Some(tx) = &self.tx {
            match tx.try_send(frame) {
                Ok(()) | Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => {}
            }
        }
    }

    /// Último estado conocido de la salida NDI.
    #[must_use]
    pub fn status(&self) -> NdiStatus {
        self.status
            .lock()
            .map(|state| state.clone())
            .unwrap_or_else(|_| NdiStatus::Error(t("estado NDI no disponible").to_owned()))
    }
}

impl Drop for NdiService {
    fn drop(&mut self) {
        // Cerrar el canal hace que el hilo salga y libere la fuente NDI.
        drop(self.tx.take());
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// Rutas candidatas del runtime NDI 6 según el sistema operativo, en orden de preferencia.
///
/// Primero se usan las instalaciones estándar de NDI Tools/Runtime. Solo si no
/// están disponibles se acepta una ruta explícita en `VISUALLAB_NDI_LIBRARY`;
/// no se carga automáticamente una librería colocada junto al ejecutable.
fn runtime_candidates() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    #[cfg(target_os = "windows")]
    {
        paths.push(PathBuf::from(
            r"C:\Program Files\NDI\NDI 6 Tools\Runtime\Processing.NDI.Lib.x64.dll",
        ));
        paths.push(PathBuf::from(
            r"C:\Program Files\NDI\NDI 6 Runtime\Processing.NDI.Lib.x64.dll",
        ));
    }
    #[cfg(target_os = "macos")]
    {
        paths.push(PathBuf::from(
            "/Library/NDI SDK for Apple/lib/macOS/libndi.dylib",
        ));
        paths.push(PathBuf::from("/usr/local/lib/libndi.dylib"));
        paths.push(PathBuf::from("/opt/homebrew/lib/libndi.dylib"));
    }
    #[cfg(target_os = "linux")]
    {
        paths.push(PathBuf::from("/usr/lib/libndi.so"));
        paths.push(PathBuf::from("/usr/local/lib/libndi.so"));
        paths.push(PathBuf::from("/usr/lib/x86_64-linux-gnu/libndi.so"));
    }
    if let Ok(path) = std::env::var(t("VISUALLAB_NDI_LIBRARY")) {
        let path = PathBuf::from(path);
        if path.is_file() {
            paths.push(path);
        }
    }
    paths
}

/// Carga el runtime NDI (ruta explícita o búsqueda automática del crate).
fn load_ndi() -> Result<Ndi, String> {
    let mut errors = Vec::new();
    for path in runtime_candidates() {
        if !path.exists() {
            continue;
        }
        match Runtime::select(&RuntimeOptions::default().library_path(&path)) {
            Ok(runtime) => match runtime.initialize() {
                Ok(ndi) => return Ok(ndi),
                Err(error) => errors.push(crate::trf!("{}: {error}", path.display())),
            },
            Err(error) => errors.push(crate::trf!("{}: {error}", path.display())),
        }
    }
    match Ndi::new() {
        Ok(ndi) => Ok(ndi),
        Err(error) => {
            errors.push(crate::trf!("búsqueda automática: {error}"));
            Err(crate::trf!(
                "No se encontró el runtime NDI 6. Instala NDI Tools/Runtime o define VISUALLAB_NDI_LIBRARY con una ruta explícita. ({})",
                errors.join(t(" | "))
            ))
        }
    }
}

/// Abre el emisor NDI; devuelve también el runtime para mantenerlo vivo.
fn open_sender(name: &str) -> Result<(Ndi, Sender), String> {
    let ndi = load_ndi()?;
    let options = SenderOptions::new(name)
        .clock_video(false)
        .clock_audio(false);
    let sender = Sender::new(&ndi, &options)
        .map_err(|error| crate::trf!("No se pudo crear la fuente NDI: {error}"))?;
    Ok((ndi, sender))
}

/// Construye y envía un fotograma RGBA.
fn send_frame(sender: &Sender, frame: NdiFrame) -> Result<(), String> {
    let rate = FrameRate::new(NDI_FPS, 1).map_err(|error| error.to_string())?;
    let video = VideoFrame::builder()
        .resolution(frame.width, frame.height)
        .pixel_format(PixelFormat::Rgba)
        .frame_rate(rate)
        .data(frame.data)
        .build()
        .map_err(|rejected| crate::trf!("Fotograma NDI inválido: {}", rejected.error()))?;
    sender
        .send_video(&video)
        .map_err(|error| crate::trf!("Error al enviar por NDI: {error}"))
}

/// Prueba de línea de comandos: carga el runtime y crea la fuente 1 segundo.
pub fn probe() -> i32 {
    match open_sender(SOURCE_NAME) {
        Ok((_ndi, sender)) => {
            let info = sender.source().map(|source| source.to_string());
            println!("NDI OK: fuente '{SOURCE_NAME}' creada ({info:?})");
            std::thread::sleep(Duration::from_millis(500));
            println!(
                "Conexiones activas: {}",
                sender.connection_count().unwrap_or(0)
            );
            0
        }
        Err(error) => {
            eprintln!("NDI ERROR: {error}");
            1
        }
    }
}
