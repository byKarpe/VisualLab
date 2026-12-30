//! Estado de la aplicación e interfaz Mac Seamless (estándar visual de OSVJ).

use crate::display::{self, MonitorInfo};
use crate::fluid::CURL_STRENGTH;
use crate::font::strip_columns;
use crate::i18n::{Language, tr};
use crate::ndi::{NDI_FPS, NdiFrame, NdiService, NdiStatus, SOURCE_NAME};
use crate::pointer::{PointerTracker, Splat};
use crate::render::{DEFAULT_CANVAS, FrameParams, Renderer};
use crate::rtmp::{
    DEFAULT_RTMP_BITRATE_KBPS, DEFAULT_RTMP_FPS, DEFAULT_RTMP_KEY, DEFAULT_RTMP_URL, RtmpConfig,
    RtmpFrame, RtmpService, RtmpStatus,
};
use crate::settings::{self, AppSettings};
use crate::splash::{SPLASH_SIZE, SplashState};
use crate::theme::{self, ThemePreset};
use crate::update::{self, UpdateInfo, UpdateState};
use eframe::egui::{
    self, Align, Align2, CentralPanel, Color32, CornerRadius, FontId, Frame, Layout, Margin, Panel,
    Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2, ViewportBuilder, ViewportCommand,
    ViewportId, WindowLevel, pos2, vec2,
};
use eframe::wgpu;
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

/// Nombre visible del programa.
pub const APP_NAME: &str = "Visual Lab";
/// Versión visible.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Lado máximo de la imagen fuente o logo antes de reducirla al subirla.
const MAX_SOURCE_SIDE: u32 = 2048;

/// Secciones de la barra lateral.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Imagen,
    Logo,
    Texto,
    Humo,
    Fuego,
    Agua,
    Burbujas,
    Lluvia,
    FxExtra,
    Salida,
}

impl Section {
    const ALL: [Self; 10] = [
        Self::Imagen,
        Self::Logo,
        Self::Texto,
        Self::Humo,
        Self::Fuego,
        Self::Agua,
        Self::Burbujas,
        Self::Lluvia,
        Self::FxExtra,
        Self::Salida,
    ];

    fn label(self, lang: Language) -> &'static str {
        match self {
            Self::Imagen => tr(lang, "Imagen", "Image"),
            Self::Logo => "Logo",
            Self::Texto => tr(lang, "Texto", "Text"),
            Self::Humo => tr(lang, "Humo", "Smoke"),
            Self::Fuego => tr(lang, "Fuego", "Fire"),
            Self::Agua => tr(lang, "Agua", "Water"),
            Self::Burbujas => tr(lang, "Burbujas", "Bubbles"),
            Self::Lluvia => tr(lang, "Lluvia", "Rain"),
            Self::FxExtra => tr(lang, "FX Extra", "Extra FX"),
            Self::Salida => tr(lang, "Salida", "Output"),
        }
    }
}

/// Modos de emisión automática para el humo de colores.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SmokeAutoMode {
    Manual,
    Bocanadas,
    Fuentes,
    Espiral,
}

impl SmokeAutoMode {
    const ALL: [Self; 4] = [Self::Manual, Self::Bocanadas, Self::Fuentes, Self::Espiral];

    fn label(self, lang: Language) -> &'static str {
        match self {
            Self::Manual => "Manual",
            Self::Bocanadas => tr(lang, "Bocanadas", "Puffs"),
            Self::Fuentes => tr(lang, "Fuentes", "Fountains"),
            Self::Espiral => tr(lang, "Espiral", "Spiral"),
        }
    }
}

/// Paleta de colores predefinidos para el humo y texto (ES, EN, RGB).
const SMOKE_PRESETS: [(&str, &str, [f32; 3]); 9] = [
    ("Arcoíris", "Rainbow", [1.00, 0.00, 0.60]),
    ("Neón Cyber", "Cyber Neon", [0.10, 0.85, 1.00]),
    ("Fuego", "Fire", [1.00, 0.42, 0.08]),
    ("Blanco", "White", [0.92, 0.95, 1.00]),
    ("Cian", "Cyan", [0.10, 0.85, 1.00]),
    ("Magenta", "Magenta", [1.00, 0.20, 0.75]),
    ("Violeta", "Violet", [0.62, 0.30, 1.00]),
    ("Naranja", "Orange", [1.00, 0.50, 0.10]),
    ("Verde", "Green", [0.25, 1.00, 0.55]),
];

/// Radio de splat por defecto en unidades del simulador (original: 0.25).
const SPLAT_RADIUS_DEFAULT: f32 = 0.25;
/// Tamaño de pincel que corresponde al radio por defecto (0.25 * 240).
const BRUSH_FOR_DEFAULT_RADIUS: f32 = 60.0;

/// Resoluciones de salida disponibles (16:9).
const RESOLUTIONS: [(u32, u32); 2] = [DEFAULT_CANVAS, (1920, 1080)];

/// Aplicación Visual Lab.
pub struct VisualLabApp {
    renderer: Option<Renderer>,
    texture_id: Option<egui::TextureId>,
    egui_renderer: Option<Arc<egui::epaint::mutex::RwLock<eframe::egui_wgpu::Renderer>>>,
    device: Option<wgpu::Device>,

    lang: Language,
    theme_preset: ThemePreset,
    theme_menu_open: bool,
    splash: SplashState,
    splash_stage: bool,
    splash_centered: bool,
    section: Section,

    // Imagen y Pixel art
    has_image: bool,
    image_name: Option<String>,
    image_error: Option<String>,
    pixel_size: f32,
    levels: f32,
    dither: bool,
    hue_cycle: f32,

    // Logo animado
    has_logo: bool,
    logo_name: Option<String>,
    logo_error: Option<String>,
    logo_enabled: bool,
    logo_scale: f32,
    logo_speed: f32,
    logo_anim: usize,
    logo_pos_x: f32,
    logo_pos_y: f32,
    logo_opacity: f32,
    logo_glow: f32,

    // Generador de textos
    text: String,
    text_speed: f32,
    text_size: f32,
    text_color_idx: usize,
    text_style: usize,
    text_anim: usize,
    text_pos_y: f32,
    text_bg_opacity: f32,
    text_glow: f32,
    text_scroll_px: f32,
    last_text_sent: String,

    // Humo de colores
    smoke_color_idx: usize,
    brush_size: f32,
    smoke_density: f32,
    half_life: f32,
    smoke_curl: f32,
    follow_cursor: bool,
    smoke_auto_mode: SmokeAutoMode,
    smoke_auto_speed: f32,
    smoke_auto_accum: f32,
    smoke_auto_step: u32,

    // Fuego
    fire_intensity: f32,
    fire_speed: f32,
    fire_palette: usize,
    fire_sparks: f32,

    // Agua
    water_intensity: f32,
    water_speed: f32,
    water_scale: f32,
    water_refraction: f32,
    water_palette: usize,
    water_level: f32,

    // Burbujas
    bubbles_intensity: f32,
    bubbles_density: f32,
    bubbles_speed: f32,
    bubbles_size: f32,
    bubbles_palette: usize,

    // Lluvia digital
    rain_intensity: f32,
    rain_speed: f32,
    rain_size: f32,
    rain_palette: usize,

    // FX Extra (Aurora, Estrellas, Caleidoscopio)
    aurora_intensity: f32,
    aurora_speed: f32,
    aurora_palette: usize,
    stars_intensity: f32,
    stars_speed: f32,
    stars_palette: usize,
    kaleido_segments: usize,

    // Salida general
    resolution: (u32, u32),
    pending_resize: Option<(u32, u32)>,

    // Interacción / fluido
    pointer_sample: Option<[f32; 2]>,
    pointer_tracker: PointerTracker,
    splats: Vec<Splat>,
    pending_clear_trail: bool,

    // NDI
    ndi: Option<NdiService>,
    ndi_enabled: bool,
    last_ndi: Instant,

    // Salida virtual HDMI / DisplayPort (ventana limpia en monitor seleccionado)
    monitors: Vec<MonitorInfo>,
    monitors_rx: Option<Receiver<Vec<MonitorInfo>>>,
    selected_monitor: usize,
    hdmi_output_open: bool,
    hdmi_fullscreen: bool,
    hdmi_always_on_top: bool,
    hdmi_fill_stretch: bool,

    // Salida RTMP (OBS / MediaMTX / streaming)
    rtmp: Option<RtmpService>,
    rtmp_url: String,
    rtmp_key: String,
    rtmp_bitrate_kbps: u32,
    rtmp_fps: u32,
    rtmp_ffmpeg_path: String,
    ffmpeg_detected: Option<String>,
    last_rtmp: Instant,

    // Actualizaciones (GitHub Releases, mismo esquema que OSVJ)
    update_state: UpdateState,
    update_rx: Option<Receiver<Result<Option<UpdateInfo>, String>>>,
    update_auto_started: bool,

    // Tiempo
    started: Instant,
    last_frame: Instant,
}

impl VisualLabApp {
    /// Crea la app a partir del contexto de eframe.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let saved = settings::load();
        theme::set_preset(&cc.egui_ctx, saved.theme);
        crate::i18n::set_global_language(saved.lang);
        let mut renderer = None;
        let mut texture_id = None;
        let mut egui_renderer = None;
        let mut device = None;
        if let Some(render_state) = cc.wgpu_render_state.as_ref()
            && let Some(mut created) =
                Renderer::new(render_state.device.clone(), render_state.queue.clone())
        {
            let id = render_state.renderer.write().register_native_texture(
                &render_state.device,
                created.canvas_view(),
                wgpu::FilterMode::Linear,
            );
            created.resize(DEFAULT_CANVAS.0, DEFAULT_CANVAS.1);
            renderer = Some(created);
            texture_id = Some(id);
            egui_renderer = Some(render_state.renderer.clone());
            device = Some(render_state.device.clone());
        }
        let now = Instant::now();
        let ffmpeg_detected = crate::rtmp::detect_ffmpeg("").map(|p| p.display().to_string());
        Self {
            renderer,
            texture_id,
            egui_renderer,
            device,
            lang: saved.lang,
            theme_preset: saved.theme,
            theme_menu_open: false,
            splash: SplashState::new(),
            splash_stage: true,
            splash_centered: false,
            section: Section::Imagen,
            has_image: false,
            image_name: None,
            image_error: None,
            pixel_size: 8.0,
            levels: 8.0,
            dither: false,
            hue_cycle: 0.0,
            has_logo: false,
            logo_name: None,
            logo_error: None,
            logo_enabled: true,
            logo_scale: 0.45,
            logo_speed: 1.0,
            logo_anim: 1,
            logo_pos_x: 0.5,
            logo_pos_y: 0.5,
            logo_opacity: 1.0,
            logo_glow: 0.35,
            text: "VISUAL LAB · NDI · RTMP".to_owned(),
            text_speed: 90.0,
            text_size: 14.0,
            text_color_idx: 4,
            text_style: 0,
            text_anim: 0,
            text_pos_y: 0.5,
            text_bg_opacity: 0.58,
            text_glow: 1.0,
            text_scroll_px: 0.0,
            last_text_sent: String::new(),
            smoke_color_idx: 0,
            brush_size: BRUSH_FOR_DEFAULT_RADIUS,
            smoke_density: 0.9,
            half_life: 1.0,
            smoke_curl: CURL_STRENGTH,
            follow_cursor: false,
            smoke_auto_mode: SmokeAutoMode::Manual,
            smoke_auto_speed: 1.0,
            smoke_auto_accum: 0.0,
            smoke_auto_step: 0,
            fire_intensity: 0.0,
            fire_speed: 1.0,
            fire_palette: 0,
            fire_sparks: 0.4,
            water_intensity: 0.0,
            water_speed: 1.0,
            water_scale: 1.2,
            water_refraction: 0.55,
            water_palette: 0,
            water_level: 1.0,
            bubbles_intensity: 0.0,
            bubbles_density: 1.0,
            bubbles_speed: 1.0,
            bubbles_size: 1.0,
            bubbles_palette: 0,
            rain_intensity: 0.0,
            rain_speed: 1.0,
            rain_size: 14.0,
            rain_palette: 0,
            aurora_intensity: 0.0,
            aurora_speed: 1.0,
            aurora_palette: 0,
            stars_intensity: 0.0,
            stars_speed: 1.0,
            stars_palette: 0,
            kaleido_segments: 0,
            resolution: DEFAULT_CANVAS,
            pending_resize: None,
            pointer_sample: None,
            pointer_tracker: PointerTracker::new(),
            splats: Vec::with_capacity(16),
            pending_clear_trail: false,
            ndi: Some(NdiService::start(SOURCE_NAME)),
            ndi_enabled: true,
            last_ndi: now.checked_sub(Duration::from_secs(1)).unwrap_or(now),
            monitors: display::default_monitors(),
            monitors_rx: Some(display::detect_monitors_async()),
            selected_monitor: 0,
            hdmi_output_open: false,
            hdmi_fullscreen: false,
            hdmi_always_on_top: true,
            hdmi_fill_stretch: false,
            rtmp: None,
            rtmp_url: DEFAULT_RTMP_URL.to_owned(),
            rtmp_key: DEFAULT_RTMP_KEY.to_owned(),
            rtmp_bitrate_kbps: DEFAULT_RTMP_BITRATE_KBPS,
            rtmp_fps: DEFAULT_RTMP_FPS,
            rtmp_ffmpeg_path: String::new(),
            ffmpeg_detected,
            last_rtmp: now.checked_sub(Duration::from_secs(1)).unwrap_or(now),
            update_state: UpdateState::Idle,
            update_rx: None,
            update_auto_started: false,
            started: now,
            last_frame: now,
        }
    }

    /// Cambia el idioma activo de la interfaz (ES / EN) y lo guarda.
    pub fn set_language(&mut self, lang: Language) {
        self.lang = lang;
        crate::i18n::set_global_language(lang);
        self.save_preferences();
    }

    fn set_theme(&mut self, ctx: &egui::Context, preset: ThemePreset) {
        self.theme_preset = preset;
        theme::set_preset(ctx, preset);
        self.save_preferences();
    }

    fn save_preferences(&self) {
        settings::save(AppSettings {
            theme: self.theme_preset,
            lang: self.lang,
        });
    }

    fn t<'a>(&self, es: &'a str, en: &'a str) -> &'a str {
        tr(self.lang, es, en)
    }

    fn frame_params(&self, time: f32) -> FrameParams {
        FrameParams {
            pixel_size: self.pixel_size,
            levels: self.levels,
            dither: self.dither,
            hue_cycle: self.hue_cycle,
            fire_intensity: self.fire_intensity,
            fire_speed: self.fire_speed,
            fire_palette: self.fire_palette as f32,
            fire_sparks: self.fire_sparks,
            half_life: self.half_life,
            smoke_curl: self.smoke_curl,
            led_enabled: !self.text.trim().is_empty(),
            led_scroll_cells: if self.text_size > 0.0 {
                self.text_scroll_px / self.text_size
            } else {
                0.0
            },
            led_size: self.text_size,
            text_style: self.text_style as f32,
            led_color: self.palette_color(self.text_color_idx, time),
            led_strip_width: strip_columns(&self.text) as f32,
            text_pos_y: self.text_pos_y,
            text_bg_opacity: self.text_bg_opacity,
            text_anim: self.text_anim as f32,
            text_glow: self.text_glow,
            backdrop_top: color32_to_rgb_f32(theme::active_palette().backdrop_top),
            backdrop_bottom: color32_to_rgb_f32(theme::active_palette().backdrop_bottom),
            rain_intensity: self.rain_intensity,
            rain_speed: self.rain_speed,
            rain_size: self.rain_size,
            rain_palette: self.rain_palette as f32,
            bubbles_intensity: self.bubbles_intensity,
            bubbles_density: self.bubbles_density,
            bubbles_speed: self.bubbles_speed,
            bubbles_size: self.bubbles_size,
            bubbles_palette: self.bubbles_palette as f32,
            water_intensity: self.water_intensity,
            water_speed: self.water_speed,
            water_scale: self.water_scale,
            water_refraction: self.water_refraction,
            water_palette: self.water_palette as f32,
            water_level: self.water_level,
            logo_enabled: self.has_logo && self.logo_enabled,
            logo_scale: self.logo_scale,
            logo_speed: self.logo_speed,
            logo_anim: self.logo_anim as f32,
            logo_pos_x: self.logo_pos_x,
            logo_pos_y: self.logo_pos_y,
            logo_opacity: self.logo_opacity,
            logo_glow: self.logo_glow,
            aurora_intensity: self.aurora_intensity,
            aurora_speed: self.aurora_speed,
            aurora_palette: self.aurora_palette as f32,
            stars_intensity: self.stars_intensity,
            stars_speed: self.stars_speed,
            stars_palette: self.stars_palette as f32,
            kaleido_segments: self.kaleido_segments as f32,
        }
    }

    fn preset_name(&self, idx: usize) -> &'static str {
        let (es, en, _) = SMOKE_PRESETS[idx.min(SMOKE_PRESETS.len() - 1)];
        tr(self.lang, es, en)
    }

    /// Calcula el color RGB activo de una paleta (soporta Arcoíris, Neón Cyber y Fuego).
    fn palette_color(&self, idx: usize, time: f32) -> [f32; 3] {
        match idx {
            0 => hsv_to_rgb(time * 0.16, 1.0, 1.0),
            1 => {
                let h = 0.52 + 0.36 * (0.5 + 0.5 * (time * 0.9).sin());
                hsv_to_rgb(h, 0.95, 1.0)
            }
            2 => {
                let h = 0.02 + 0.10 * (0.5 + 0.5 * (time * 1.1).sin());
                hsv_to_rgb(h, 0.98, 1.0)
            }
            other => SMOKE_PRESETS[other.min(SMOKE_PRESETS.len() - 1)].2,
        }
    }

    /// Color del colorante para el humo en este fotograma.
    fn smoke_dye_color(&self, time: f32) -> [f32; 3] {
        let base = self.palette_color(self.smoke_color_idx, time);
        let gain = 0.15 * self.smoke_density;
        [base[0] * gain, base[1] * gain, base[2] * gain]
    }

    /// Genera splats automáticos de humo de colores según el modo elegido.
    fn emit_auto_smoke(&mut self, time: f32, dt: f32) {
        if self.smoke_auto_mode == SmokeAutoMode::Manual {
            return;
        }
        let speed = self.smoke_auto_speed.max(0.1);
        match self.smoke_auto_mode {
            SmokeAutoMode::Manual => {}
            SmokeAutoMode::Bocanadas => {
                self.smoke_auto_accum += dt * speed;
                if self.smoke_auto_accum >= 0.42 {
                    self.smoke_auto_accum = 0.0;
                    self.smoke_auto_step = self.smoke_auto_step.wrapping_add(1);
                    let s = self.smoke_auto_step as f32;
                    let u = 0.18 + 0.64 * fract_f32((s * 0.754_877_7).sin().abs() * 43.1);
                    let v = 0.22 + 0.56 * fract_f32((s * 0.569_840_3).cos().abs() * 29.7);
                    let angle = s * 2.399_963_2;
                    let force = 1200.0 * speed;
                    let color = self.smoke_dye_color(time + s * 0.35);
                    self.splats.push(Splat {
                        u,
                        v,
                        dx: angle.cos() * force,
                        dy: angle.sin() * force,
                        color,
                    });
                }
            }
            SmokeAutoMode::Fuentes => {
                self.smoke_auto_accum += dt * speed;
                if self.smoke_auto_accum >= 0.08 {
                    self.smoke_auto_accum = 0.0;
                    for (idx, u) in [0.25_f32, 0.50, 0.75].iter().enumerate() {
                        let phase = time * 1.6 * speed + idx as f32 * 2.1;
                        let dx = phase.sin() * 480.0;
                        let dy = -1150.0 * (0.8 + 0.2 * phase.cos());
                        let color = self.smoke_dye_color(time + idx as f32 * 0.85);
                        self.splats.push(Splat {
                            u: *u + phase.sin() * 0.03,
                            v: 0.92,
                            dx,
                            dy,
                            color,
                        });
                    }
                }
            }
            SmokeAutoMode::Espiral => {
                let t = time * 1.8 * speed;
                for arm in 0..2 {
                    let a = t + arm as f32 * std::f32::consts::PI;
                    let r = 0.16 + 0.09 * (t * 0.6).sin();
                    let u = 0.5 + a.cos() * r * 0.8;
                    let v = 0.5 + a.sin() * r;
                    let dx = -a.sin() * 900.0 * speed;
                    let dy = a.cos() * 900.0 * speed;
                    let color = self.smoke_dye_color(time + arm as f32 * 1.5);
                    self.splats.push(Splat {
                        u,
                        v,
                        dx,
                        dy,
                        color,
                    });
                }
            }
        }
    }

    /// Carga una imagen de fondo desde una ruta (argumento de línea de comandos).
    pub fn load_image_path(&mut self, path: &Path) {
        self.load_image(path);
    }

    fn pick_image(&mut self) {
        let title = self.t("Imágenes", "Images");
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(title, &["png", "jpg", "jpeg", "webp", "bmp"])
            .pick_file()
        {
            self.load_image(&path);
        }
    }

    fn load_image(&mut self, path: &Path) {
        self.image_error = None;
        match decode_scaled_rgba(path) {
            Ok(rgba) => {
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.set_source_image(&rgba);
                }
                self.has_image = true;
                self.image_name = path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned());
            }
            Err(error) => {
                self.image_error = Some(error);
            }
        }
    }

    fn clear_image(&mut self) {
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.clear_source_image();
        }
        self.has_image = false;
        self.image_name = None;
        self.image_error = None;
    }

    fn pick_logo(&mut self) {
        let title = self.t("Logos (PNG, WebP, JPG)", "Logos (PNG, WebP, JPG)");
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(title, &["png", "webp", "jpg", "jpeg", "bmp"])
            .pick_file()
        {
            self.load_logo(&path);
        }
    }

    fn load_logo(&mut self, path: &Path) {
        self.logo_error = None;
        match decode_scaled_rgba(path) {
            Ok(rgba) => {
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.set_logo_image(&rgba);
                }
                self.has_logo = true;
                self.logo_enabled = true;
                self.logo_name = path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned());
            }
            Err(error) => {
                self.logo_error = Some(error);
            }
        }
    }

    fn clear_logo(&mut self) {
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.clear_logo_image();
        }
        self.has_logo = false;
        self.logo_name = None;
        self.logo_error = None;
    }

    fn ndi_line(&self) -> (String, Color32) {
        match &self.ndi {
            None => (
                self.t("NDI: detenido", "NDI: stopped").to_owned(),
                theme::TEXT_FAINT,
            ),
            Some(service) => match service.status() {
                NdiStatus::Starting => (
                    self.t("NDI: iniciando…", "NDI: starting…").to_owned(),
                    theme::YELLOW,
                ),
                NdiStatus::Running {
                    source,
                    connections,
                } => {
                    let receivers = if connections == 1 {
                        self.t("1 receptor", "1 receiver").to_owned()
                    } else {
                        format!("{connections} {}", self.t("receptores", "receivers"))
                    };
                    (
                        format!(
                            "{} · {source} · {receivers}",
                            self.t("NDI: emitiendo", "NDI: live")
                        ),
                        theme::GREEN,
                    )
                }
                NdiStatus::Error(error) => (
                    format!(
                        "{} · {error}",
                        self.t("NDI: no disponible", "NDI: unavailable")
                    ),
                    RED_SOFT,
                ),
            },
        }
    }

    fn rtmp_line(&self) -> (String, Color32) {
        match &self.rtmp {
            None => (
                self.t("RTMP: detenido", "RTMP: stopped").to_owned(),
                theme::TEXT_FAINT,
            ),
            Some(service) => match service.status() {
                RtmpStatus::Starting => (
                    self.t("RTMP: conectando…", "RTMP: connecting…").to_owned(),
                    theme::YELLOW,
                ),
                RtmpStatus::Streaming {
                    endpoint,
                    frames_sent,
                } => (
                    format!(
                        "{} · {endpoint} ({frames_sent} f)",
                        self.t("RTMP: transmitiendo", "RTMP: streaming")
                    ),
                    theme::GREEN,
                ),
                RtmpStatus::Error(error) => (format!("RTMP: error · {error}"), RED_SOFT),
            },
        }
    }

    fn toggle_ndi(&mut self) {
        if self.ndi.is_some() {
            self.ndi = None;
            self.ndi_enabled = false;
        } else {
            self.ndi = Some(NdiService::start(SOURCE_NAME));
            self.ndi_enabled = true;
            self.last_ndi = self
                .started
                .checked_sub(Duration::from_secs(1))
                .unwrap_or(self.started);
        }
    }

    fn toggle_rtmp(&mut self) {
        if self.rtmp.is_some() {
            self.rtmp = None;
        } else {
            self.start_rtmp();
        }
    }

    fn start_rtmp(&mut self) {
        let config = RtmpConfig {
            url: self.rtmp_url.clone(),
            stream_key: self.rtmp_key.clone(),
            width: self.resolution.0,
            height: self.resolution.1,
            fps: self.rtmp_fps,
            bitrate_kbps: self.rtmp_bitrate_kbps,
            ffmpeg_path: self.rtmp_ffmpeg_path.clone(),
        };
        self.rtmp = Some(RtmpService::start(config));
        self.last_rtmp = self
            .started
            .checked_sub(Duration::from_secs(1))
            .unwrap_or(self.started);
    }

    fn refresh_monitors(&mut self) {
        self.monitors_rx = Some(display::detect_monitors_async());
    }

    fn poll_monitors(&mut self) {
        let Some(result) = self.monitors_rx.as_ref().map(Receiver::try_recv) else {
            return;
        };
        match result {
            Ok(list) => {
                if !list.is_empty() {
                    self.monitors = list;
                    if self.selected_monitor >= self.monitors.len() {
                        self.selected_monitor = 0;
                    } else if self.selected_monitor == 0
                        && self.monitors.len() > 1
                        && let Some(idx) = self.monitors.iter().position(|m| !m.primary)
                    {
                        self.selected_monitor = idx;
                    }
                }
                self.monitors_rx = None;
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                self.monitors_rx = None;
            }
        }
    }

    /// Lanza una comprobación de actualizaciones en segundo plano.
    fn start_update_check(&mut self) {
        if matches!(self.update_state, UpdateState::Checking) {
            return;
        }
        self.update_state = UpdateState::Checking;
        self.update_rx = Some(update::check_async());
    }

    /// Recoge el resultado de la comprobación en curso, si ya terminó.
    fn poll_updates(&mut self) {
        let Some(result) = self.update_rx.as_ref().map(Receiver::try_recv) else {
            return;
        };
        match result {
            Ok(Ok(Some(info))) => {
                self.update_state = UpdateState::Available(info);
                self.update_rx = None;
            }
            Ok(Ok(None)) => {
                self.update_state = UpdateState::UpToDate;
                self.update_rx = None;
            }
            Ok(Err(error)) => {
                self.update_state = UpdateState::Error(error);
                self.update_rx = None;
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                self.update_rx = None;
            }
        }
    }

    /// Renderiza la ventana de salida limpia (Clean Feed) para HDMI / DisplayPort.
    fn show_hdmi_output_viewport(&mut self, ctx: &egui::Context) {
        if !self.hdmi_output_open {
            return;
        }
        let Some(texture_id) = self.texture_id else {
            return;
        };
        let monitor = self
            .monitors
            .get(self.selected_monitor)
            .cloned()
            .unwrap_or_else(|| display::default_monitors().remove(0));

        let title = format!(
            "{APP_NAME} · {} ({})",
            self.t("Salida HDMI/DP", "HDMI/DP Output"),
            monitor.label
        );
        let mut builder = ViewportBuilder::default()
            .with_title(title)
            .with_decorations(false)
            .with_resizable(true)
            .with_position([monitor.x as f32, monitor.y as f32])
            .with_inner_size([monitor.width as f32, monitor.height as f32]);

        if self.hdmi_fullscreen {
            builder = builder.with_fullscreen(true);
        }
        if self.hdmi_always_on_top {
            builder = builder.with_always_on_top();
        }

        let stretch = self.hdmi_fill_stretch;
        let aspect = self.resolution.0 as f32 / self.resolution.1.max(1) as f32;
        let mut close_requested = false;

        ctx.show_viewport_immediate(
            ViewportId::from_hash_of("visual-lab-hdmi-clean-feed"),
            builder,
            |ui, _class| {
                if ui.input(|i| i.viewport().close_requested() || i.key_pressed(egui::Key::Escape))
                {
                    close_requested = true;
                }
                CentralPanel::default()
                    .frame(Frame::NONE.fill(Color32::BLACK))
                    .show(ui, |ui| {
                        let avail = ui.available_size();
                        let draw_size = if stretch {
                            avail
                        } else {
                            let scale = (avail.x / aspect).min(avail.y);
                            vec2((scale * aspect).max(1.0), scale.max(1.0))
                        };
                        let pad = (avail - draw_size) * 0.5;
                        let rect = Rect::from_min_size(ui.min_rect().min + pad, draw_size);
                        ui.put(
                            rect,
                            egui::Image::new(egui::load::SizedTexture::new(texture_id, draw_size))
                                .fit_to_exact_size(draw_size),
                        );
                    });
            },
        );

        if close_requested {
            self.hdmi_output_open = false;
        }
    }
}

/// Rojo suave para errores, legible sobre el vidrio oscuro.
const RED_SOFT: Color32 = Color32::from_rgb(255, 130, 130);

impl eframe::App for VisualLabApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        // Fase 1: Splash Screen independiente antes de abrir la ventana principal.
        if self.splash_stage {
            if !self.splash_centered
                && let Some(mon) = ctx.input(|i| i.viewport().monitor_size)
            {
                let x = ((mon.x - SPLASH_SIZE[0]) * 0.5).max(0.0);
                let y = ((mon.y - SPLASH_SIZE[1]) * 0.5).max(0.0);
                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos2(x, y)));
                self.splash_centered = true;
            }
            if self.splash.show_standalone(ui, APP_VERSION, self.lang) {
                self.splash_stage = false;
                let main_size = vec2(1360.0, 860.0);
                ctx.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::Normal));
                ctx.send_viewport_cmd(ViewportCommand::Resizable(true));
                ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(MIN_WINDOW));
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(main_size));
                if let Some(mon) = ctx.input(|i| i.viewport().monitor_size) {
                    let x = ((mon.x - main_size.x) * 0.5).max(0.0);
                    let y = ((mon.y - main_size.y) * 0.5).max(0.0);
                    ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos2(x, y)));
                }
            }
            ctx.request_repaint();
            return;
        }

        let now = Instant::now();
        let dt = now
            .duration_since(self.last_frame)
            .as_secs_f32()
            .clamp(0.001, 0.1);
        self.last_frame = now;
        self.poll_updates();
        self.poll_monitors();
        if !self.update_auto_started && now.duration_since(self.started) >= Duration::from_secs(3) {
            self.update_auto_started = true;
            self.start_update_check();
        }

        theme::draw_seamless_background(ui.painter(), ui.max_rect());
        theme::handle_window_resize(ui);

        // Franja superior integrada de 44 px con semáforos, arrastre y menú de temas.
        Panel::top("franja-titulo")
            .exact_size(theme::TITLEBAR_HEIGHT)
            .resizable(false)
            .frame(Frame::NONE)
            .show(ui, |ui| {
                self.titlebar_with_theme_menu(ui);
            });

        // Barra de estado inferior.
        Panel::bottom("estado")
            .exact_size(28.0)
            .resizable(false)
            .frame(Frame::NONE.inner_margin(Margin::symmetric(12, 2)))
            .show(ui, |ui| self.status_bar(ui));

        // Barra lateral de iconos de 68 px.
        Panel::left("lateral")
            .resizable(false)
            .exact_size(theme::SIDEBAR_WIDTH)
            .frame(Frame::NONE.inner_margin(Margin::symmetric(0, 6)))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| self.sidebar(ui));
            });

        // Panel de controles a la derecha.
        Panel::right("controles")
            .resizable(false)
            .exact_size(344.0)
            .frame(Frame::NONE.inner_margin(Margin::symmetric(10, 10)))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.controls_panel(ui));
            });

        // Vista previa / interacción.
        CentralPanel::default()
            .frame(Frame::NONE.inner_margin(Margin::symmetric(6, 10)))
            .show(ui, |ui| self.preview_panel(ui));

        self.finish_frame(&ctx, now, dt);
        self.show_hdmi_output_viewport(&ctx);
        self.show_theme_menu_popup(&ctx);
        self.splash.show(&ctx, APP_VERSION, self.lang);
    }
}

impl VisualLabApp {
    /// Franja superior con arrastre de ventana y botón de menú rápido de Temas.
    fn titlebar_with_theme_menu(&mut self, ui: &mut Ui) {
        let rect = ui.max_rect();
        theme::titlebar_drag_area(ui, APP_NAME);

        // Botón "Temas ▾" en la esquina superior derecha de la barra de título.
        let pal = theme::active_palette();
        let label = format!("{} ▾", self.t("Temas", "Themes"));
        let btn_rect = Rect::from_min_size(
            pos2(rect.right() - 108.0, rect.center().y - 12.0),
            vec2(92.0, 24.0),
        );
        let response = ui.interact(
            btn_rect,
            ui.scope_id().with("titlebar-theme-btn"),
            Sense::click(),
        );
        let fill = if self.theme_menu_open || response.hovered() {
            theme::GLASS_FILL_HOVER
        } else {
            theme::GLASS_FILL
        };
        let border = if self.theme_menu_open {
            pal.accent
        } else {
            theme::GLASS_BORDER
        };
        ui.painter().rect(
            btn_rect,
            CornerRadius::same(12),
            fill,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        ui.painter().circle_filled(
            pos2(btn_rect.left() + 14.0, btn_rect.center().y),
            4.5,
            pal.accent,
        );
        ui.painter().text(
            pos2(btn_rect.left() + 26.0, btn_rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(11.0),
            theme::TEXT,
        );
        if response.clicked() {
            self.theme_menu_open = !self.theme_menu_open;
        }
    }

    /// Menú desplegable flotante de Temas (estilo OSVJ) accesible desde cualquier pestaña.
    fn show_theme_menu_popup(&mut self, ctx: &egui::Context) {
        if !self.theme_menu_open {
            return;
        }
        let lang = self.lang;
        let screen = ctx.viewport_rect();
        let popup_pos = pos2(screen.right() - 236.0, theme::TITLEBAR_HEIGHT + 4.0);
        let mut close_menu = false;

        egui::Area::new(egui::Id::unique("visual-lab-theme-menu"))
            .order(egui::Order::Foreground)
            .fixed_pos(popup_pos)
            .show(ctx, |ui| {
                theme::popup_frame().show(ui, |ui| {
                    ui.set_min_width(204.0);
                    ui.horizontal(|ui| {
                        ui.label(theme::section(tr(lang, "Menú de temas", "Theme menu")));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("✕").size(11.0).color(theme::TEXT_DIM),
                                    )
                                    .frame(false),
                                )
                                .clicked()
                            {
                                close_menu = true;
                            }
                        });
                    });
                    ui.add_space(6.0);
                    for preset in ThemePreset::ALL {
                        let active = self.theme_preset == preset;
                        let p = preset.palette();
                        let (row_rect, resp) =
                            ui.allocate_exact_size(vec2(204.0, 30.0), Sense::click());
                        let bg = if active {
                            p.accent_dim
                        } else if resp.hovered() {
                            theme::GLASS_FILL_HOVER
                        } else {
                            Color32::TRANSPARENT
                        };
                        let stroke = if active {
                            Stroke::new(1.0, p.accent)
                        } else {
                            Stroke::NONE
                        };
                        ui.painter().rect(
                            row_rect,
                            CornerRadius::same(10),
                            bg,
                            stroke,
                            StrokeKind::Inside,
                        );
                        let c = pos2(row_rect.left() + 16.0, row_rect.center().y);
                        ui.painter().circle_filled(c, 7.0, p.backdrop_bottom);
                        ui.painter()
                            .circle_stroke(c, 7.0, Stroke::new(2.0, p.accent));
                        ui.painter().text(
                            pos2(row_rect.left() + 32.0, row_rect.center().y),
                            Align2::LEFT_CENTER,
                            preset.label(lang.is_english()),
                            FontId::proportional(12.0),
                            if active {
                                Color32::WHITE
                            } else {
                                theme::TEXT_DIM
                            },
                        );
                        if resp.clicked() {
                            self.set_theme(ctx, preset);
                            close_menu = true;
                        }
                    }
                });
            });

        if close_menu || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.theme_menu_open = false;
        }
    }
    fn status_bar(&mut self, ui: &mut Ui) {
        let pal = theme::active_palette();
        let (ndi_text, ndi_color) = self.ndi_line();
        let compact_ndi = if ndi_text.chars().count() > 50 {
            let cut: String = ndi_text.chars().take(47).collect();
            format!("{cut}…")
        } else {
            ndi_text
        };
        ui.horizontal_centered(|ui| {
            let (dot_rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
            ui.painter()
                .circle_filled(dot_rect.center(), 3.5, ndi_color);
            ui.label(RichText::new(compact_ndi).size(11.0).color(theme::TEXT_DIM));

            if self.hdmi_output_open {
                ui.add_space(10.0);
                let (dot_rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
                ui.painter()
                    .circle_filled(dot_rect.center(), 3.5, pal.accent);
                ui.label(
                    RichText::new(self.t("HDMI/DP: activo", "HDMI/DP: active"))
                        .size(11.0)
                        .color(theme::TEXT),
                );
            }

            if self.rtmp.is_some() {
                ui.add_space(10.0);
                let (rtmp_text, rtmp_color) = self.rtmp_line();
                let compact_rtmp = if rtmp_text.chars().count() > 40 {
                    let cut: String = rtmp_text.chars().take(37).collect();
                    format!("{cut}…")
                } else {
                    rtmp_text
                };
                let (dot_rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
                ui.painter()
                    .circle_filled(dot_rect.center(), 3.5, rtmp_color);
                ui.label(
                    RichText::new(compact_rtmp)
                        .size(11.0)
                        .color(theme::TEXT_DIM),
                );
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Acceso rápido de idioma ES / EN en la barra de estado
                let lang_btn = ui.add(
                    egui::Button::new(
                        RichText::new(self.lang.code())
                            .size(10.5)
                            .color(theme::TEXT),
                    )
                    .fill(theme::GLASS_FILL)
                    .stroke(Stroke::new(1.0, theme::GLASS_BORDER))
                    .corner_radius(CornerRadius::same(8)),
                );
                if lang_btn
                    .on_hover_text(self.t("Cambiar idioma a English", "Switch language to Español"))
                    .clicked()
                {
                    let next = self.lang.toggle();
                    self.set_language(next);
                }

                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!(
                        "v{} · {}×{} · {} fps",
                        APP_VERSION, self.resolution.0, self.resolution.1, NDI_FPS
                    ))
                    .size(11.0)
                    .color(theme::TEXT_FAINT),
                );
                if let UpdateState::Available(info) = &self.update_state {
                    let label = format!("{} v{}", self.t("Actualización", "Update"), info.version);
                    if theme::pill_button(ui, &label).clicked() {
                        let url = info
                            .download_url
                            .clone()
                            .unwrap_or_else(|| info.url.clone());
                        let _ = update::open_url(&url);
                    }
                }
            });
        });
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 4.0);
            for section in Section::ALL {
                if rail_item(ui, section, self.section == section, self.lang) {
                    self.section = section;
                }
            }
        });
    }

    fn controls_panel(&mut self, ui: &mut Ui) {
        match self.section {
            Section::Imagen => self.section_imagen(ui),
            Section::Logo => self.section_logo(ui),
            Section::Texto => self.section_texto(ui),
            Section::Humo => self.section_humo(ui),
            Section::Fuego => self.section_fuego(ui),
            Section::Agua => self.section_agua(ui),
            Section::Burbujas => self.section_burbujas(ui),
            Section::Lluvia => self.section_lluvia(ui),
            Section::FxExtra => self.section_fx_extra(ui),
            Section::Salida => self.section_salida(ui),
        }
    }

    fn section_imagen(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(
                lang,
                "Imagen de fondo",
                "Background image",
            )));
            ui.add_space(4.0);
            if self.has_image {
                ui.label(
                    RichText::new(self.image_name.as_deref().unwrap_or(tr(
                        lang,
                        "Imagen cargada",
                        "Image loaded",
                    )))
                    .size(13.0)
                    .color(theme::TEXT),
                );
            } else {
                ui.label(
                    RichText::new(tr(
                        lang,
                        "Sin imagen: se muestra el fondo continuo de Visual Lab.",
                        "No image: showing Visual Lab's seamless backdrop.",
                    ))
                    .size(12.0)
                    .color(theme::TEXT_DIM),
                );
            }
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if theme::primary_action_button(ui, tr(lang, "Cargar imagen…", "Load image…"))
                    .clicked()
                {
                    self.pick_image();
                }
                if self.has_image && theme::pill_button(ui, tr(lang, "Quitar", "Remove")).clicked()
                {
                    self.clear_image();
                }
            });
            if let Some(error) = &self.image_error {
                ui.add_space(6.0);
                ui.label(RichText::new(error).size(11.0).color(RED_SOFT));
            }
        });
        ui.add_space(10.0);
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(lang, "Píxel Art", "Pixel Art")));
            ui.add_space(4.0);
            ui.add(
                egui::Slider::new(&mut self.pixel_size, 1.0..=32.0)
                    .step_by(1.0)
                    .fixed_decimals(0)
                    .text(tr(lang, "Píxel", "Pixel")),
            );
            ui.add(
                egui::Slider::new(&mut self.levels, 2.0..=16.0)
                    .step_by(1.0)
                    .fixed_decimals(0)
                    .text(tr(lang, "Colores", "Colors")),
            );
            ui.add(
                egui::Slider::new(&mut self.hue_cycle, 0.0..=1.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Ciclo de color", "Hue cycle")),
            );
            ui.add_space(6.0);
            ui.checkbox(
                &mut self.dither,
                tr(lang, "Trama Bayer (dither)", "Bayer dithering"),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(tr(
                    lang,
                    "Formatos: PNG, JPG, WebP y BMP. Ajusta el tamaño de bloque y la posterización.",
                    "Formats: PNG, JPG, WebP and BMP. Adjust block size and color quantization.",
                ))
                .size(11.0)
                .color(theme::TEXT_FAINT),
            );
        });
    }

    fn section_logo(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(lang, "Logo animado", "Animated logo")));
            ui.add_space(4.0);
            if self.has_logo {
                ui.label(
                    RichText::new(self.logo_name.as_deref().unwrap_or(tr(
                        lang,
                        "Logo cargado",
                        "Logo loaded",
                    )))
                    .size(13.0)
                    .color(theme::TEXT),
                );
            } else {
                ui.label(
                    RichText::new(tr(
                        lang,
                        "Carga un logo (recomendado PNG con fondo transparente).",
                        "Load a logo (transparent PNG recommended).",
                    ))
                    .size(12.0)
                    .color(theme::TEXT_DIM),
                );
            }
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if theme::primary_action_button(ui, tr(lang, "Cargar logo…", "Load logo…"))
                    .clicked()
                {
                    self.pick_logo();
                }
                if self.has_logo && theme::pill_button(ui, tr(lang, "Quitar", "Remove")).clicked() {
                    self.clear_logo();
                }
            });
            if let Some(error) = &self.logo_error {
                ui.add_space(6.0);
                ui.label(RichText::new(error).size(11.0).color(RED_SOFT));
            }
            if self.has_logo {
                ui.add_space(8.0);
                ui.checkbox(
                    &mut self.logo_enabled,
                    tr(lang, "Mostrar logo en escena", "Show logo in scene"),
                );
            }
        });
        ui.add_space(10.0);
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(lang, "Animación", "Animation")));
            ui.add_space(6.0);
            let anims = [
                tr(lang, "Fijo", "Static"),
                tr(lang, "Pulso", "Pulse"),
                tr(lang, "Flotar", "Float"),
                tr(lang, "Rotar 2D", "Spin 2D"),
                tr(lang, "Giro 3D", "3D Flip"),
                tr(lang, "Rebote DVD", "DVD Bounce"),
                "Glitch",
            ];
            ui.horizontal_wrapped(|ui| {
                for (idx, name) in anims.iter().enumerate() {
                    let active = self.logo_anim == idx;
                    let clicked = if active {
                        theme::primary_action_button(ui, name).clicked()
                    } else {
                        theme::pill_button(ui, name).clicked()
                    };
                    if clicked {
                        self.logo_anim = idx;
                    }
                }
            });
            ui.add_space(8.0);
            ui.add(
                egui::Slider::new(&mut self.logo_scale, 0.1..=1.5)
                    .fixed_decimals(2)
                    .text(tr(lang, "Tamaño", "Scale")),
            );
            ui.add(
                egui::Slider::new(&mut self.logo_speed, 0.2..=3.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Velocidad", "Speed")),
            );
            ui.add(
                egui::Slider::new(&mut self.logo_opacity, 0.0..=1.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Opacidad", "Opacity")),
            );
            ui.add(
                egui::Slider::new(&mut self.logo_glow, 0.0..=1.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Brillo borde", "Edge glow")),
            );
            if self.logo_anim != 5 {
                ui.add(
                    egui::Slider::new(&mut self.logo_pos_x, 0.05..=0.95)
                        .fixed_decimals(2)
                        .text(tr(lang, "Posición X", "Position X")),
                );
                ui.add(
                    egui::Slider::new(&mut self.logo_pos_y, 0.05..=0.95)
                        .fixed_decimals(2)
                        .text(tr(lang, "Posición Y", "Position Y")),
                );
            }
        });
    }

    fn section_texto(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(
                lang,
                "Generador de textos",
                "Text generator",
            )));
            ui.add_space(4.0);
            ui.add(
                egui::TextEdit::singleline(&mut self.text)
                    .hint_text(tr(
                        lang,
                        "Escribe el texto… (vacío lo apaga)",
                        "Type text… (empty hides it)",
                    ))
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(8.0);
            ui.label(theme::section(tr(lang, "Estilo visual", "Visual style")));
            ui.add_space(4.0);
            let styles = [
                tr(lang, "Cartel LED", "LED Sign"),
                tr(lang, "Neón", "Neon"),
                tr(lang, "Título", "Title"),
                tr(lang, "Onda", "Wave"),
                "Glitch",
            ];
            ui.horizontal_wrapped(|ui| {
                for (idx, name) in styles.iter().enumerate() {
                    let active = self.text_style == idx;
                    let clicked = if active {
                        theme::primary_action_button(ui, name).clicked()
                    } else {
                        theme::pill_button(ui, name).clicked()
                    };
                    if clicked {
                        self.text_style = idx;
                    }
                }
            });
            ui.add_space(8.0);
            ui.label(theme::section(tr(lang, "Animación", "Animation")));
            ui.add_space(4.0);
            let anims = [
                tr(lang, "Deslizar", "Scroll"),
                tr(lang, "Fijo", "Static"),
                tr(lang, "Pulso", "Pulse"),
                tr(lang, "Onda", "Wave"),
                tr(lang, "Rebote", "Bounce"),
            ];
            ui.horizontal_wrapped(|ui| {
                for (idx, name) in anims.iter().enumerate() {
                    let active = self.text_anim == idx;
                    let clicked = if active {
                        theme::primary_action_button(ui, name).clicked()
                    } else {
                        theme::pill_button(ui, name).clicked()
                    };
                    if clicked {
                        self.text_anim = idx;
                    }
                }
            });
            ui.add_space(8.0);
            if self.text_anim == 0 {
                ui.add(
                    egui::Slider::new(&mut self.text_speed, -300.0..=300.0)
                        .step_by(5.0)
                        .fixed_decimals(0)
                        .text(tr(lang, "Velocidad (px/s)", "Speed (px/s)")),
                );
            }
            ui.add(
                egui::Slider::new(&mut self.text_size, 4.0..=32.0)
                    .step_by(1.0)
                    .fixed_decimals(0)
                    .text(tr(lang, "Tamaño", "Size")),
            );
            ui.add(
                egui::Slider::new(&mut self.text_pos_y, 0.12..=0.88)
                    .fixed_decimals(2)
                    .text(tr(lang, "Posición vertical", "Vertical pos")),
            );
            ui.add(
                egui::Slider::new(&mut self.text_glow, 0.0..=2.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Brillo / Halo", "Glow")),
            );
            ui.add(
                egui::Slider::new(&mut self.text_bg_opacity, 0.0..=1.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Opacidad fondo", "Background opacity")),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if theme::pill_button(ui, tr(lang, "Sin fondo (0%)", "No background (0%)"))
                    .clicked()
                {
                    self.text_bg_opacity = 0.0;
                }
                if theme::pill_button(ui, tr(lang, "Fondo suave (58%)", "Soft band (58%)"))
                    .clicked()
                {
                    self.text_bg_opacity = 0.58;
                }
            });
        });
        ui.add_space(10.0);
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(lang, "Color del texto", "Text color")));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for (index, (es, en, rgb)) in SMOKE_PRESETS.iter().enumerate() {
                    if color_chip(
                        ui,
                        *rgb,
                        self.text_color_idx == index,
                        tr(lang, es, en),
                        index == 0,
                    ) {
                        self.text_color_idx = index;
                    }
                }
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(self.preset_name(self.text_color_idx))
                    .size(12.0)
                    .color(theme::TEXT_DIM),
            );
        });
    }

    fn section_humo(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(lang, "Color del humo", "Smoke color")));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for (index, (es, en, rgb)) in SMOKE_PRESETS.iter().enumerate() {
                    if color_chip(
                        ui,
                        *rgb,
                        self.smoke_color_idx == index,
                        tr(lang, es, en),
                        index == 0,
                    ) {
                        self.smoke_color_idx = index;
                    }
                }
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(self.preset_name(self.smoke_color_idx))
                    .size(12.0)
                    .color(theme::TEXT_DIM),
            );
        });
        ui.add_space(10.0);
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(
                lang,
                "Emisión automática",
                "Auto emission",
            )));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for mode in SmokeAutoMode::ALL {
                    let active = self.smoke_auto_mode == mode;
                    let clicked = if active {
                        theme::primary_action_button(ui, mode.label(lang)).clicked()
                    } else {
                        theme::pill_button(ui, mode.label(lang)).clicked()
                    };
                    if clicked {
                        self.smoke_auto_mode = mode;
                    }
                }
            });
            if self.smoke_auto_mode != SmokeAutoMode::Manual {
                ui.add_space(6.0);
                ui.add(
                    egui::Slider::new(&mut self.smoke_auto_speed, 0.3..=2.5)
                        .fixed_decimals(2)
                        .text(tr(lang, "Velocidad auto", "Auto speed")),
                );
            }
        });
        ui.add_space(10.0);
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(
                lang,
                "Pincel y física",
                "Brush & physics",
            )));
            ui.add_space(4.0);
            ui.add(
                egui::Slider::new(&mut self.brush_size, 8.0..=120.0)
                    .step_by(1.0)
                    .fixed_decimals(0)
                    .text(tr(lang, "Tamaño", "Size")),
            );
            ui.add(
                egui::Slider::new(&mut self.smoke_density, 0.2..=1.5)
                    .fixed_decimals(2)
                    .text(tr(lang, "Densidad", "Density")),
            );
            ui.add(
                egui::Slider::new(&mut self.half_life, 0.4..=4.0)
                    .fixed_decimals(1)
                    .text(tr(lang, "Duración (s)", "Duration (s)")),
            );
            ui.add(
                egui::Slider::new(&mut self.smoke_curl, 5.0..=60.0)
                    .step_by(1.0)
                    .fixed_decimals(0)
                    .text(tr(lang, "Vorticidad", "Vorticity")),
            );
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let follow_text = if self.follow_cursor {
                    tr(lang, "Seguir cursor: Sí", "Follow cursor: On")
                } else {
                    tr(lang, "Seguir cursor: No", "Follow cursor: Off")
                };
                let follow = if self.follow_cursor {
                    theme::primary_action_button(ui, follow_text)
                } else {
                    theme::pill_button(ui, follow_text)
                };
                if follow.clicked() {
                    self.follow_cursor = !self.follow_cursor;
                    self.pointer_tracker.reset();
                }
                if theme::pill_button(ui, tr(lang, "Limpiar humo", "Clear smoke")).clicked() {
                    self.pending_clear_trail = true;
                }
            });
        });
    }

    fn section_fuego(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(
                lang,
                "Fuego procedural",
                "Procedural fire",
            )));
            ui.add_space(4.0);
            ui.add(
                egui::Slider::new(&mut self.fire_intensity, 0.0..=1.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Intensidad", "Intensity")),
            );
            ui.add(
                egui::Slider::new(&mut self.fire_speed, 0.2..=3.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Velocidad", "Speed")),
            );
            ui.add(
                egui::Slider::new(&mut self.fire_sparks, 0.0..=1.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Chispas / Brasas", "Sparks / Embers")),
            );
            ui.add_space(8.0);
            ui.label(theme::section(tr(lang, "Paleta", "Palette")));
            ui.add_space(4.0);
            let palettes = [
                tr(lang, "Clásico", "Classic"),
                tr(lang, "Verde", "Green"),
                tr(lang, "Azul", "Blue"),
                tr(lang, "Violeta", "Violet"),
            ];
            ui.horizontal_wrapped(|ui| {
                for (index, name) in palettes.iter().enumerate() {
                    let active = self.fire_palette == index;
                    let clicked = if active {
                        theme::primary_action_button(ui, name).clicked()
                    } else {
                        theme::pill_button(ui, name).clicked()
                    };
                    if clicked {
                        self.fire_palette = index;
                    }
                }
            });
            ui.add_space(8.0);
            ui.label(
                RichText::new(tr(
                    lang,
                    "Fuego animado con chispas ascendentes desde el borde inferior.",
                    "Animated flames with rising embers from the bottom edge.",
                ))
                .size(11.0)
                .color(theme::TEXT_FAINT),
            );
        });
    }

    fn section_agua(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(lang, "Sistema de agua", "Water system")));
            ui.add_space(4.0);
            ui.add(
                egui::Slider::new(&mut self.water_intensity, 0.0..=1.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Intensidad", "Intensity")),
            );
            ui.add(
                egui::Slider::new(&mut self.water_speed, 0.2..=3.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Velocidad", "Speed")),
            );
            ui.add(
                egui::Slider::new(&mut self.water_scale, 0.5..=3.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Escala ondas", "Wave scale")),
            );
            ui.add(
                egui::Slider::new(&mut self.water_refraction, 0.0..=1.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Refracción", "Refraction")),
            );
            ui.add(
                egui::Slider::new(&mut self.water_level, 0.2..=1.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Nivel (1 = total)", "Level (1 = full)")),
            );
            ui.add_space(8.0);
            ui.label(theme::section(tr(lang, "Paleta", "Palette")));
            ui.add_space(4.0);
            let palettes = [
                tr(lang, "Océano", "Ocean"),
                tr(lang, "Turquesa", "Turquoise"),
                tr(lang, "Neón", "Neon"),
                tr(lang, "Cristal", "Crystal"),
            ];
            ui.horizontal_wrapped(|ui| {
                for (index, name) in palettes.iter().enumerate() {
                    let active = self.water_palette == index;
                    let clicked = if active {
                        theme::primary_action_button(ui, name).clicked()
                    } else {
                        theme::pill_button(ui, name).clicked()
                    };
                    if clicked {
                        self.water_palette = index;
                    }
                }
            });
            ui.add_space(8.0);
            ui.label(
                RichText::new(tr(
                    lang,
                    "Genera ondas de refracción sobre el fondo, cáusticas luminosas y línea de oleaje.",
                    "Creates background refraction waves, shimmering caustics, and a water surface line.",
                ))
                .size(11.0)
                .color(theme::TEXT_FAINT),
            );
        });
    }

    fn section_burbujas(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(
                lang,
                "Sistema de burbujas",
                "Bubble system",
            )));
            ui.add_space(4.0);
            ui.add(
                egui::Slider::new(&mut self.bubbles_intensity, 0.0..=1.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Intensidad", "Intensity")),
            );
            ui.add(
                egui::Slider::new(&mut self.bubbles_density, 0.3..=2.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Densidad", "Density")),
            );
            ui.add(
                egui::Slider::new(&mut self.bubbles_speed, 0.2..=3.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Velocidad", "Speed")),
            );
            ui.add(
                egui::Slider::new(&mut self.bubbles_size, 0.5..=2.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Tamaño", "Size")),
            );
            ui.add_space(8.0);
            ui.label(theme::section(tr(lang, "Paleta", "Palette")));
            ui.add_space(4.0);
            let palettes = [
                tr(lang, "Iridiscente", "Iridescent"),
                tr(lang, "Cian", "Cyan"),
                "Magenta",
                tr(lang, "Dorado", "Gold"),
                tr(lang, "Arcoíris", "Rainbow"),
            ];
            ui.horizontal_wrapped(|ui| {
                for (index, name) in palettes.iter().enumerate() {
                    let active = self.bubbles_palette == index;
                    let clicked = if active {
                        theme::primary_action_button(ui, name).clicked()
                    } else {
                        theme::pill_button(ui, name).clicked()
                    };
                    if clicked {
                        self.bubbles_palette = index;
                    }
                }
            });
            ui.add_space(8.0);
            ui.label(
                RichText::new(tr(
                    lang,
                    "Burbujas translúcidas con brillos especulares y borde iridiscente que ascienden por la escena.",
                    "Translucent rising bubbles with specular highlights and iridescent rims.",
                ))
                .size(11.0)
                .color(theme::TEXT_FAINT),
            );
        });
    }

    fn section_lluvia(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(lang, "Lluvia digital", "Digital rain")));
            ui.add_space(4.0);
            ui.add(
                egui::Slider::new(&mut self.rain_intensity, 0.0..=1.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Intensidad", "Intensity")),
            );
            ui.add(
                egui::Slider::new(&mut self.rain_speed, 0.2..=3.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Velocidad", "Speed")),
            );
            ui.add(
                egui::Slider::new(&mut self.rain_size, 6.0..=28.0)
                    .step_by(1.0)
                    .fixed_decimals(0)
                    .text(tr(lang, "Tamaño", "Size")),
            );
            ui.add_space(8.0);
            ui.label(theme::section(tr(lang, "Paleta", "Palette")));
            ui.add_space(4.0);
            let palettes = [
                tr(lang, "Verde", "Green"),
                tr(lang, "Cian", "Cyan"),
                "Magenta",
            ];
            ui.horizontal_wrapped(|ui| {
                for (index, name) in palettes.iter().enumerate() {
                    let active = self.rain_palette == index;
                    let clicked = if active {
                        theme::primary_action_button(ui, name).clicked()
                    } else {
                        theme::pill_button(ui, name).clicked()
                    };
                    if clicked {
                        self.rain_palette = index;
                    }
                }
            });
        });
    }

    fn section_fx_extra(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(
                lang,
                "Aurora / Ondas de plasma",
                "Aurora / Plasma waves",
            )));
            ui.add_space(4.0);
            ui.add(
                egui::Slider::new(&mut self.aurora_intensity, 0.0..=1.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Intensidad", "Intensity")),
            );
            ui.add(
                egui::Slider::new(&mut self.aurora_speed, 0.2..=3.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Velocidad", "Speed")),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for (idx, name) in ["Boreal", "Synthwave", "Solar"].iter().enumerate() {
                    let active = self.aurora_palette == idx;
                    let clicked = if active {
                        theme::primary_action_button(ui, name).clicked()
                    } else {
                        theme::pill_button(ui, name).clicked()
                    };
                    if clicked {
                        self.aurora_palette = idx;
                    }
                }
            });
        });
        ui.add_space(10.0);
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(
                lang,
                "Túnel estelar / Warp",
                "Starfield / Warp",
            )));
            ui.add_space(4.0);
            ui.add(
                egui::Slider::new(&mut self.stars_intensity, 0.0..=1.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Intensidad", "Intensity")),
            );
            ui.add(
                egui::Slider::new(&mut self.stars_speed, 0.2..=3.0)
                    .fixed_decimals(2)
                    .text(tr(lang, "Velocidad", "Speed")),
            );
            ui.add_space(6.0);
            let palettes = [
                tr(lang, "Blanco", "White"),
                tr(lang, "Cian", "Cyan"),
                tr(lang, "Arcoíris", "Rainbow"),
            ];
            ui.horizontal_wrapped(|ui| {
                for (idx, name) in palettes.iter().enumerate() {
                    let active = self.stars_palette == idx;
                    let clicked = if active {
                        theme::primary_action_button(ui, name).clicked()
                    } else {
                        theme::pill_button(ui, name).clicked()
                    };
                    if clicked {
                        self.stars_palette = idx;
                    }
                }
            });
        });
        ui.add_space(10.0);
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(lang, "Caleidoscopio", "Kaleidoscope")));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for (segs, label) in [
                    (0, tr(lang, "Apagado", "Off")),
                    (4, "4x"),
                    (6, "6x"),
                    (8, "8x"),
                    (12, "12x"),
                ] {
                    let active = self.kaleido_segments == segs;
                    let clicked = if active {
                        theme::primary_action_button(ui, label).clicked()
                    } else {
                        theme::pill_button(ui, label).clicked()
                    };
                    if clicked {
                        self.kaleido_segments = segs;
                    }
                }
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new(tr(
                    lang,
                    "Refleja el fondo, humo, agua, fuego y aurora en simetría radial en tiempo real.",
                    "Mirrors background, smoke, water, fire, and aurora with real-time radial symmetry.",
                ))
                .size(11.0)
                .color(theme::TEXT_FAINT),
            );
        });
    }

    fn section_salida(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        let ctx = ui.ctx().clone();

        // Apariencia: Temas (estilo OSVJ) + Idioma (ES / EN) + Splash
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(
                lang,
                "Temas e idioma (OSVJ)",
                "Themes & Language (OSVJ)",
            )));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for candidate in [Language::Es, Language::En] {
                    let active = self.lang == candidate;
                    let clicked = if active {
                        theme::primary_action_button(ui, candidate.name()).clicked()
                    } else {
                        theme::pill_button(ui, candidate.name()).clicked()
                    };
                    if clicked {
                        self.set_language(candidate);
                    }
                }
                if theme::pill_button(ui, tr(lang, "Ver Splash", "Show Splash")).clicked() {
                    self.splash.restart();
                }
            });
            ui.add_space(8.0);
            ui.label(theme::section(tr(lang, "Tema visual", "Visual theme")));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for preset in ThemePreset::ALL {
                    let active = self.theme_preset == preset;
                    let label = preset.label(lang.is_english());
                    let clicked = if active {
                        theme::primary_action_button(ui, label).clicked()
                    } else {
                        theme::pill_button(ui, label).clicked()
                    };
                    if clicked && !active {
                        self.set_theme(&ctx, preset);
                    }
                }
            });
        });

        ui.add_space(10.0);
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(
                lang,
                "Resolución de salida",
                "Output resolution",
            )));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for (w, h) in RESOLUTIONS {
                    let label = format!("{w}×{h}");
                    let active = self.resolution == (w, h);
                    let clicked = if active {
                        theme::primary_action_button(ui, &label).clicked()
                    } else {
                        theme::pill_button(ui, &label).clicked()
                    };
                    if clicked && !active {
                        self.resolution = (w, h);
                        self.pending_resize = Some((w, h));
                    }
                }
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "NDI: {NDI_FPS} fps · {}",
                    tr(
                        lang,
                        "HDMI/DP a velocidad nativa GPU.",
                        "HDMI/DP at native GPU speed."
                    )
                ))
                .size(11.0)
                .color(theme::TEXT_FAINT),
            );
        });

        ui.add_space(10.0);
        // Salida Virtual HDMI / DisplayPort
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(
                lang,
                "Salida virtual HDMI / DP",
                "Virtual HDMI / DP Output",
            )));
            ui.add_space(4.0);
            ui.label(
                RichText::new(tr(
                    lang,
                    "Abre una ventana limpia (sin bordes ni interfaz) en la pantalla HDMI o DisplayPort elegida para capturarla desde otro PC.",
                    "Opens a borderless clean feed on the selected HDMI or DisplayPort monitor for direct hardware capture.",
                ))
                .size(11.0)
                .color(theme::TEXT_DIM),
            );
            ui.add_space(8.0);
            for (idx, monitor) in self.monitors.clone().iter().enumerate() {
                let active = self.selected_monitor == idx;
                let clicked = if active {
                    theme::primary_action_button(ui, &monitor.summary()).clicked()
                } else {
                    theme::pill_button(ui, &monitor.summary()).clicked()
                };
                if clicked {
                    self.selected_monitor = idx;
                }
                ui.add_space(4.0);
            }
            ui.add_space(4.0);
            ui.checkbox(
                &mut self.hdmi_fullscreen,
                tr(
                    lang,
                    "Modo pantalla completa exclusiva",
                    "Exclusive fullscreen mode",
                ),
            );
            ui.checkbox(
                &mut self.hdmi_always_on_top,
                tr(
                    lang,
                    "Siempre encima (oculta barra de tareas)",
                    "Always on top (hides taskbar)",
                ),
            );
            ui.checkbox(
                &mut self.hdmi_fill_stretch,
                tr(
                    lang,
                    "Estirar para llenar toda la pantalla",
                    "Stretch to fill screen",
                ),
            );
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let label = if self.hdmi_output_open {
                    tr(lang, "Cerrar salida HDMI/DP", "Close HDMI/DP output")
                } else {
                    tr(lang, "Abrir salida HDMI/DP", "Open HDMI/DP output")
                };
                let clicked = if self.hdmi_output_open {
                    theme::pill_button(ui, label).clicked()
                } else {
                    theme::primary_action_button(ui, label).clicked()
                };
                if clicked {
                    self.hdmi_output_open = !self.hdmi_output_open;
                }
                if theme::pill_button(ui, tr(lang, "Detectar pantallas", "Detect displays"))
                    .clicked()
                {
                    self.refresh_monitors();
                }
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(tr(
                    lang,
                    "Pulsa ESC sobre la ventana de salida para cerrarla rápidamente.",
                    "Press ESC on the output window to close it quickly.",
                ))
                .size(11.0)
                .color(theme::TEXT_FAINT),
            );
        });

        ui.add_space(10.0);
        // Salida RTMP para OBS / streaming
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(
                lang,
                "Salida RTMP (OBS / Streaming)",
                "RTMP Output (OBS / Streaming)",
            )));
            ui.add_space(4.0);
            let (rtmp_text, rtmp_color) = self.rtmp_line();
            ui.label(RichText::new(rtmp_text).size(12.0).color(rtmp_color));
            ui.add_space(6.0);
            ui.label(
                RichText::new(tr(lang, "Servidor RTMP", "RTMP Server"))
                    .size(11.0)
                    .color(theme::TEXT_DIM),
            );
            ui.add(
                egui::TextEdit::singleline(&mut self.rtmp_url)
                    .hint_text(DEFAULT_RTMP_URL)
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(tr(
                    lang,
                    "Clave de transmisión (opcional)",
                    "Stream key (optional)",
                ))
                .size(11.0)
                .color(theme::TEXT_DIM),
            );
            ui.add(
                egui::TextEdit::singleline(&mut self.rtmp_key)
                    .hint_text(DEFAULT_RTMP_KEY)
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(6.0);
            ui.add(
                egui::Slider::new(&mut self.rtmp_bitrate_kbps, 1500..=15_000)
                    .step_by(500.0)
                    .text("Bitrate (kbps)"),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("FPS:").size(11.5).color(theme::TEXT_DIM));
                for fps in [30_u32, 60] {
                    let active = self.rtmp_fps == fps;
                    let label = format!("{fps} fps");
                    let clicked = if active {
                        theme::primary_action_button(ui, &label).clicked()
                    } else {
                        theme::pill_button(ui, &label).clicked()
                    };
                    if clicked {
                        self.rtmp_fps = fps;
                    }
                }
            });
            ui.add_space(8.0);
            let streaming = self.rtmp.is_some();
            let btn_label = if streaming {
                tr(lang, "Detener RTMP", "Stop RTMP")
            } else {
                tr(lang, "Iniciar RTMP", "Start RTMP")
            };
            let clicked = if streaming {
                theme::pill_button(ui, btn_label).clicked()
            } else {
                theme::primary_action_button(ui, btn_label).clicked()
            };
            if clicked {
                self.toggle_rtmp();
            }
            ui.add_space(6.0);
            let ff_info = match &self.ffmpeg_detected {
                Some(path) => format!("{} ({path})", tr(lang, "ffmpeg listo", "ffmpeg ready")),
                None => tr(
                    lang,
                    "ffmpeg no detectado en PATH (instálalo o pon ffmpeg.exe junto al .exe)",
                    "ffmpeg not found in PATH (install it or place ffmpeg.exe beside the .exe)",
                )
                .to_owned(),
            };
            ui.label(RichText::new(ff_info).size(10.5).color(theme::TEXT_FAINT));
        });

        ui.add_space(10.0);
        // Salida NDI
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(lang, "Salida NDI", "NDI Output")));
            ui.add_space(4.0);
            let (text, color) = self.ndi_line();
            ui.label(RichText::new(text).size(12.0).color(color));
            ui.add_space(8.0);
            let label = if self.ndi_enabled {
                tr(lang, "Detener NDI", "Stop NDI")
            } else {
                tr(lang, "Iniciar NDI", "Start NDI")
            };
            let clicked = if self.ndi_enabled {
                theme::pill_button(ui, label).clicked()
            } else {
                theme::primary_action_button(ui, label).clicked()
            };
            if clicked {
                self.toggle_ndi();
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new(format!(
                    "{} «{SOURCE_NAME}».",
                    tr(
                        lang,
                        "En Resolume Arena abre una fuente NDI y elige",
                        "In Resolume Arena add an NDI source and choose"
                    )
                ))
                .size(11.0)
                .color(theme::TEXT_FAINT),
            );
        });

        ui.add_space(10.0);
        self.updates_card(ui);
    }

    /// Tarjeta de actualizaciones (GitHub Releases, igual que OSVJ).
    fn updates_card(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        let available = match &self.update_state {
            UpdateState::Available(info) => Some(info.clone()),
            _ => None,
        };
        let checking = matches!(self.update_state, UpdateState::Checking);
        let (status_text, status_color) = match &self.update_state {
            UpdateState::Idle => (
                tr(lang, "Sin comprobar todavía.", "Not checked yet.").to_owned(),
                theme::TEXT_FAINT,
            ),
            UpdateState::Checking => (
                tr(lang, "Buscando actualizaciones…", "Checking for updates…").to_owned(),
                theme::YELLOW,
            ),
            UpdateState::UpToDate => (
                tr(
                    lang,
                    "Tenés la última versión publicada.",
                    "You are on the latest release.",
                )
                .to_owned(),
                theme::GREEN,
            ),
            UpdateState::Error(error) => (
                format!(
                    "{}: {error}",
                    tr(lang, "No se pudo comprobar", "Check failed")
                ),
                RED_SOFT,
            ),
            UpdateState::Available(info) => (
                format!(
                    "{} v{}",
                    tr(lang, "Nueva versión disponible:", "New version available:"),
                    info.version
                ),
                theme::TEXT,
            ),
        };
        let notes = available
            .as_ref()
            .map(|info| info.notes.lines().take(4).collect::<Vec<_>>().join(" "))
            .unwrap_or_default();
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(tr(lang, "Actualizaciones", "Updates")));
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "{}: v{APP_VERSION}",
                    tr(lang, "Versión actual", "Current version")
                ))
                .size(12.0)
                .color(theme::TEXT_DIM),
            );
            ui.label(RichText::new(status_text).size(11.5).color(status_color));
            if !notes.is_empty() {
                ui.label(RichText::new(notes).size(11.0).color(theme::TEXT_FAINT));
            }
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if let Some(info) = &available {
                    let dl = format!("{} v{}", tr(lang, "Descargar", "Download"), info.version);
                    if theme::primary_action_button(ui, &dl).clicked() {
                        let url = info
                            .download_url
                            .clone()
                            .unwrap_or_else(|| info.url.clone());
                        if let Err(error) = update::open_url(&url) {
                            self.update_state = UpdateState::Error(error);
                        }
                    }
                    if theme::pill_button(ui, tr(lang, "Ver release", "View release")).clicked() {
                        let _ = update::open_url(&info.url);
                    }
                } else if theme::pill_button(
                    ui,
                    if checking {
                        tr(lang, "Buscando…", "Checking…")
                    } else {
                        tr(lang, "Buscar actualizaciones", "Check for updates")
                    },
                )
                .clicked()
                    && !checking
                {
                    self.start_update_check();
                }
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new("byKarpe´s Projects · Open Source under MIT License.")
                    .size(10.5)
                    .color(theme::TEXT_FAINT),
            );
        });
    }

    fn preview_panel(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        let avail = ui.available_size();
        let hint_h = 22.0;
        let max_w = (avail.x - 28.0).max(160.0);
        let max_h = (avail.y - 28.0 - hint_h).max(90.0);
        let scale = (max_w / 16.0).min(max_h / 9.0);
        let size = vec2((16.0 * scale).floor(), (9.0 * scale).floor());
        let top_pad = ((avail.y - hint_h - size.y) * 0.42).max(0.0);
        ui.add_space(top_pad);

        let mut pointer_sample = None;
        ui.vertical_centered(|ui| match (self.texture_id, &self.renderer) {
            (Some(texture_id), Some(_)) => {
                let image = egui::Image::new(egui::load::SizedTexture::new(texture_id, size))
                    .corner_radius(12.0)
                    .fit_to_exact_size(size);
                let response = ui.add(image);
                let rect = response.rect;
                ui.painter().rect_stroke(
                    rect,
                    CornerRadius::same(12),
                    Stroke::new(1.0, theme::GLASS_BORDER),
                    StrokeKind::Inside,
                );
                if !self.splash.is_active() {
                    let hit = ui.interact(
                        rect,
                        ui.scope_id().with("vista-previa"),
                        Sense::click_and_drag(),
                    );
                    let hovered = hit.hovered() || response.hovered();
                    let down = ui.input(|i| i.pointer.primary_down());
                    let pos = ui.input(|i| i.pointer.interact_pos());
                    if let Some(pos) = pos {
                        let touching =
                            hit.is_pointer_button_down_on() || hit.dragged() || (down && hovered);
                        let active = touching || (self.follow_cursor && hovered);
                        if active {
                            let u = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                            let v = ((pos.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
                            pointer_sample = Some([u, v]);
                        }
                    }
                }
            }
            _ => {
                let _ = ui.allocate_ui_with_layout(
                    size,
                    Layout::centered_and_justified(egui::Direction::TopDown),
                    |ui| {
                        ui.label(
                            RichText::new(tr(
                                lang,
                                "No hay GPU disponible para renderizar la vista previa.",
                                "No GPU available to render the preview.",
                            ))
                            .size(13.0)
                            .color(theme::TEXT_DIM),
                        );
                    },
                );
            }
        });

        let hint = match self.section {
            Section::Humo => tr(
                lang,
                "Arrastra sobre la vista previa para pintar humo o activa emisión automática",
                "Drag on the preview to paint smoke or enable auto emission",
            ),
            Section::Imagen if !self.has_image => tr(
                lang,
                "Carga una imagen de fondo o activa efectos directamente",
                "Load a background image or enable effects directly",
            ),
            Section::Logo if !self.has_logo => tr(
                lang,
                "Carga un logo PNG transparente para animarlo sobre la escena",
                "Load a transparent PNG logo to animate over the scene",
            ),
            Section::Texto => tr(
                lang,
                "Personaliza estilo (LED, Neón, Título, Onda, Glitch) y animación",
                "Customize style (LED, Neon, Title, Wave, Glitch) and animation",
            ),
            Section::Agua => tr(
                lang,
                "Sube la intensidad para activar ondas, cáusticas y refracción",
                "Raise intensity to enable waves, caustics, and refraction",
            ),
            Section::Burbujas => tr(
                lang,
                "Sube la intensidad para activar las burbujas iridiscentes",
                "Raise intensity to enable iridescent bubbles",
            ),
            Section::Lluvia => tr(
                lang,
                "Sube la intensidad para activar la lluvia digital",
                "Raise intensity to enable digital rain",
            ),
            Section::FxExtra => tr(
                lang,
                "Combina Aurora, Túnel Estelar y Caleidoscopio con cualquier capa",
                "Combine Aurora, Starfield, and Kaleidoscope with any layer",
            ),
            _ => tr(
                lang,
                "La vista previa muestra exactamente lo que sale por NDI, HDMI/DP y RTMP",
                "Preview matches exact NDI, HDMI/DP, and RTMP output",
            ),
        };
        ui.add_space(8.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(hint).size(11.0).color(theme::TEXT_FAINT));
        });

        self.pointer_sample = pointer_sample;
    }

    fn finish_frame(&mut self, ctx: &egui::Context, now: Instant, dt: f32) {
        if let Some((width, height)) = self.pending_resize.take()
            && let Some(renderer) = self.renderer.as_mut()
        {
            renderer.resize(width, height);
            if let (Some(egui_renderer), Some(device), Some(texture_id)) =
                (&self.egui_renderer, &self.device, self.texture_id)
            {
                egui_renderer.write().update_egui_texture_from_wgpu_texture(
                    device,
                    renderer.canvas_view(),
                    wgpu::FilterMode::Linear,
                    texture_id,
                );
            }
            if self.rtmp.is_some() {
                self.start_rtmp();
            }
        }

        if self.pending_clear_trail {
            if let Some(renderer) = self.renderer.as_mut() {
                renderer.clear_fluid();
            }
            self.pointer_tracker.reset();
            self.pending_clear_trail = false;
        }

        let time = now.duration_since(self.started).as_secs_f32();

        if self.text != self.last_text_sent {
            if let Some(renderer) = self.renderer.as_mut() {
                renderer.set_led_text(&self.text);
            }
            self.last_text_sent = self.text.clone();
        }
        let strip_px = strip_columns(&self.text) as f32 * self.text_size;
        if strip_px > 0.0 && self.text_anim == 0 {
            self.text_scroll_px = (self.text_scroll_px + self.text_speed * dt).rem_euclid(strip_px);
        } else if strip_px == 0.0 {
            self.text_scroll_px = 0.0;
        }

        let params = self.frame_params(time);
        let aspect = self.resolution.0 as f32 / self.resolution.1 as f32;
        let dye_color = self.smoke_dye_color(time);
        self.splats.clear();
        let sample = self.pointer_sample.take();
        self.pointer_tracker
            .sample(sample, dye_color, aspect, &mut self.splats);
        self.emit_auto_smoke(time, dt);
        let radius = SPLAT_RADIUS_DEFAULT * (self.brush_size / BRUSH_FOR_DEFAULT_RADIUS);

        let Some(renderer) = self.renderer.as_mut() else {
            ctx.request_repaint();
            return;
        };
        renderer.render(&params, time, dt, &self.splats, radius);

        let want_ndi = self.ndi_enabled
            && self.ndi.is_some()
            && now.duration_since(self.last_ndi) >= Duration::from_secs_f32(1.0 / NDI_FPS as f32);
        let want_rtmp = self.rtmp.as_ref().is_some_and(|svc| {
            let interval = Duration::from_secs_f32(1.0 / svc.fps().max(1) as f32);
            now.duration_since(self.last_rtmp) >= interval
        });

        if (want_ndi || want_rtmp)
            && let Some(bytes) = renderer.readback()
        {
            let (width, height) = renderer.canvas_size();
            if want_ndi && want_rtmp {
                self.last_ndi = now;
                self.last_rtmp = now;
                if let Some(service) = &self.rtmp {
                    service.try_send(RtmpFrame {
                        width,
                        height,
                        data: bytes.clone(),
                    });
                }
                if let Some(service) = &self.ndi {
                    service.try_send(NdiFrame {
                        width,
                        height,
                        data: bytes,
                    });
                }
            } else if want_ndi {
                self.last_ndi = now;
                if let Some(service) = &self.ndi {
                    service.try_send(NdiFrame {
                        width,
                        height,
                        data: bytes,
                    });
                }
            } else if want_rtmp {
                self.last_rtmp = now;
                if let Some(service) = &self.rtmp {
                    service.try_send(RtmpFrame {
                        width,
                        height,
                        data: bytes,
                    });
                }
            }
        }
        ctx.request_repaint();
    }
}

fn decode_scaled_rgba(path: &Path) -> Result<image::RgbaImage, String> {
    let decoded =
        image::open(path).map_err(|error| format!("No se pudo abrir la imagen: {error}"))?;
    let mut rgba = decoded.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w > MAX_SOURCE_SIDE || h > MAX_SOURCE_SIDE {
        let scale = MAX_SOURCE_SIDE as f32 / w.max(h) as f32;
        let nw = ((w as f32 * scale).round() as u32).max(1);
        let nh = ((h as f32 * scale).round() as u32).max(1);
        rgba = image::imageops::resize(&rgba, nw, nh, image::imageops::FilterType::Triangle);
    }
    Ok(rgba)
}

fn fract_f32(v: f32) -> f32 {
    v - v.floor()
}

/// Dibuja un ítem de la barra lateral con el acento del tema activo.
fn rail_item(ui: &mut Ui, section: Section, active: bool, lang: Language) -> bool {
    let label = section.label(lang);
    let pal = theme::active_palette();
    let [ar, ag, ab, _] = pal.accent.to_srgba_unmultiplied();
    let (rect, response) = ui.allocate_exact_size(vec2(52.0, 48.0), Sense::click());
    let id = egui::Id::unique(("rail-item", section as u8));
    let t = ui.ctx().animate_bool_with_time(id, response.hovered(), 0.2);
    let radius = CornerRadius::same(13);
    if active {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            radius,
            Stroke::new(5.0, Color32::from_rgba_unmultiplied(ar, ag, ab, 36)),
            StrokeKind::Outside,
        );
        ui.painter().rect(
            rect,
            radius,
            pal.accent_dim,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(ar, ag, ab, 170)),
            StrokeKind::Inside,
        );
        let bar = Rect::from_center_size(pos2(rect.left() + 2.0, rect.center().y), vec2(3.0, 16.0));
        ui.painter().rect_filled(
            bar.expand(2.0),
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(ar, ag, ab, 60),
        );
        ui.painter()
            .rect_filled(bar, CornerRadius::same(4), pal.accent);
    } else if t > 0.01 {
        ui.painter().rect(
            rect,
            radius,
            theme::GLASS_FILL.lerp_to_gamma(theme::GLASS_FILL_HOVER, t),
            Stroke::new(1.0, theme::HAIRLINE),
            StrokeKind::Inside,
        );
    }
    let fg = if active {
        Color32::WHITE
    } else if response.hovered() {
        theme::TEXT
    } else {
        theme::TEXT_DIM
    };
    paint_rail_icon(
        ui.painter(),
        pos2(rect.center().x, rect.top() + 18.0),
        section,
        fg,
    );
    ui.painter().text(
        pos2(rect.center().x, rect.bottom() - 9.0),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(8.2),
        if active {
            theme::TEXT
        } else {
            theme::TEXT_FAINT
        },
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    response.on_hover_text(label).clicked()
}

/// Iconos vectoriales sencillos para la barra lateral.
fn paint_rail_icon(painter: &egui::Painter, c: Pos2, section: Section, color: Color32) {
    let stroke = Stroke::new(1.4, color);
    match section {
        Section::Imagen => {
            let rect = Rect::from_center_size(c, vec2(16.0, 12.0));
            painter.rect_stroke(rect, CornerRadius::same(3), stroke, StrokeKind::Inside);
            painter.circle_filled(pos2(c.x - 3.5, c.y - 2.5), 1.5, color);
            painter.add(egui::Shape::line(
                vec![
                    pos2(rect.left() + 2.0, rect.bottom() - 2.0),
                    pos2(c.x - 1.5, c.y + 1.0),
                    pos2(c.x + 2.0, c.y + 3.0),
                    pos2(rect.right() - 2.0, rect.bottom() - 2.0),
                ],
                stroke,
            ));
        }
        Section::Logo => {
            let diamond = vec![
                pos2(c.x, c.y - 8.0),
                pos2(c.x + 8.0, c.y),
                pos2(c.x, c.y + 8.0),
                pos2(c.x - 8.0, c.y),
                pos2(c.x, c.y - 8.0),
            ];
            painter.add(egui::Shape::line(diamond, stroke));
            painter.circle_filled(c, 2.2, color);
        }
        Section::Texto => {
            let cell = 2.8_f32;
            for row in 0..5 {
                for col in 0..5 {
                    let lit = row == 0 || col == 2;
                    let center = pos2(
                        c.x + (col as f32 - 2.0) * cell,
                        c.y + (row as f32 - 2.0) * cell,
                    );
                    let rect = Rect::from_center_size(center, vec2(2.0, 2.0));
                    if lit {
                        painter.rect_filled(rect, CornerRadius::same(1), color);
                    } else {
                        painter.rect_filled(
                            rect,
                            CornerRadius::same(1),
                            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 55),
                        );
                    }
                }
            }
        }
        Section::Humo => {
            for offset in [-4.5_f32, 0.0, 4.5] {
                let mut points = Vec::with_capacity(11);
                for step in 0..=10 {
                    let t = step as f32 / 10.0;
                    let x = c.x - 7.5 + 15.0 * t;
                    let y = c.y + offset + (t * std::f32::consts::TAU * 1.2).sin() * 2.0;
                    points.push(pos2(x, y));
                }
                painter.add(egui::Shape::line(points, stroke));
            }
        }
        Section::Fuego => {
            let flame = vec![
                pos2(c.x, c.y - 8.0),
                pos2(c.x + 4.5, c.y - 1.0),
                pos2(c.x + 5.5, c.y + 4.5),
                pos2(c.x + 2.0, c.y + 7.5),
                pos2(c.x - 2.0, c.y + 7.5),
                pos2(c.x - 5.5, c.y + 4.5),
                pos2(c.x - 4.5, c.y - 1.0),
                pos2(c.x, c.y - 8.0),
            ];
            painter.add(egui::Shape::line(flame, stroke));
        }
        Section::Agua => {
            let drop = vec![
                pos2(c.x, c.y - 8.0),
                pos2(c.x + 5.5, c.y + 1.5),
                pos2(c.x + 4.5, c.y + 6.0),
                pos2(c.x, c.y + 8.0),
                pos2(c.x - 4.5, c.y + 6.0),
                pos2(c.x - 5.5, c.y + 1.5),
                pos2(c.x, c.y - 8.0),
            ];
            painter.add(egui::Shape::line(drop, stroke));
        }
        Section::Burbujas => {
            painter.circle_stroke(pos2(c.x - 2.5, c.y + 2.0), 4.8, stroke);
            painter.circle_stroke(pos2(c.x + 4.5, c.y - 3.5), 3.0, stroke);
            painter.circle_filled(pos2(c.x - 4.0, c.y + 0.5), 1.1, color);
        }
        Section::Lluvia => {
            let columns = [(-5.0_f32, 6), (0.0, 9), (5.0, 4)];
            for (offset_x, lit_rows) in columns {
                for row in 0..5 {
                    let center = pos2(c.x + offset_x, c.y - 5.5 + row as f32 * 2.8);
                    let rect = Rect::from_center_size(center, vec2(2.2, 2.0));
                    let strong = row < lit_rows - 4 || row == 4;
                    if strong {
                        painter.rect_filled(rect, CornerRadius::same(1), color);
                    } else {
                        painter.rect_filled(
                            rect,
                            CornerRadius::same(1),
                            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 70),
                        );
                    }
                }
            }
        }
        Section::FxExtra => {
            let star = vec![
                pos2(c.x, c.y - 8.0),
                pos2(c.x + 2.2, c.y - 2.2),
                pos2(c.x + 8.0, c.y),
                pos2(c.x + 2.2, c.y + 2.2),
                pos2(c.x, c.y + 8.0),
                pos2(c.x - 2.2, c.y + 2.2),
                pos2(c.x - 8.0, c.y),
                pos2(c.x - 2.2, c.y - 2.2),
                pos2(c.x, c.y - 8.0),
            ];
            painter.add(egui::Shape::line(star, stroke));
        }
        Section::Salida => {
            let screen = Rect::from_center_size(pos2(c.x, c.y - 1.0), vec2(16.0, 11.0));
            painter.rect_stroke(screen, CornerRadius::same(3), stroke, StrokeKind::Inside);
            painter.line_segment([pos2(c.x, screen.bottom()), pos2(c.x, c.y + 7.5)], stroke);
            painter.line_segment(
                [pos2(c.x - 4.5, c.y + 7.5), pos2(c.x + 4.5, c.y + 7.5)],
                stroke,
            );
        }
    }
}

/// Muestra de color circular para elegir el tono.
fn color_chip(ui: &mut Ui, rgb: [f32; 3], active: bool, name: &str, rainbow: bool) -> bool {
    let pal = theme::active_palette();
    let (rect, response) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    let center = rect.center();
    if active {
        ui.painter()
            .circle_stroke(center, 14.5, Stroke::new(2.0, pal.accent));
    } else if response.hovered() {
        ui.painter()
            .circle_stroke(center, 14.0, Stroke::new(1.0, theme::GLASS_BORDER));
    }
    if rainbow {
        paint_rainbow_disc(ui.painter(), center, 10.5);
    } else {
        let color = Color32::from_rgb(
            (rgb[0] * 255.0).round() as u8,
            (rgb[1] * 255.0).round() as u8,
            (rgb[2] * 255.0).round() as u8,
        );
        ui.painter().circle_filled(center, 10.5, color);
    }
    if active {
        ui.painter().circle_stroke(
            center,
            10.5,
            Stroke::new(1.2, Color32::from_white_alpha(160)),
        );
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), name));
    response.on_hover_text(name).clicked()
}

/// Disco con degradado arcoíris para la opción «Arcoíris».
fn paint_rainbow_disc(painter: &egui::Painter, center: Pos2, radius: f32) {
    const SEGMENTS: usize = 18;
    for i in 0..SEGMENTS {
        let a0 = std::f32::consts::TAU * i as f32 / SEGMENTS as f32;
        let a1 = std::f32::consts::TAU * (i + 1) as f32 / SEGMENTS as f32;
        let c0 = hsv_to_rgb(i as f32 / SEGMENTS as f32, 1.0, 1.0);
        let c1 = hsv_to_rgb((i + 1) as f32 / SEGMENTS as f32, 1.0, 1.0);
        let to_color = |c: [f32; 3]| {
            Color32::from_rgb(
                (c[0] * 255.0).round() as u8,
                (c[1] * 255.0).round() as u8,
                (c[2] * 255.0).round() as u8,
            )
        };
        let mid = [
            (c0[0] + c1[0]) * 0.5,
            (c0[1] + c1[1]) * 0.5,
            (c0[2] + c1[2]) * 0.5,
        ];
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(center, to_color(mid));
        mesh.colored_vertex(center + vec2(a0.cos(), a0.sin()) * radius, to_color(c0));
        mesh.colored_vertex(center + vec2(a1.cos(), a1.sin()) * radius, to_color(c1));
        mesh.add_triangle(0, 1, 2);
        painter.add(egui::Shape::mesh(mesh));
    }
}

/// Convierte HSV (h 0..1, s 0..1, v 0..1) a RGB lineal 0..1.
fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [f32; 3] {
    let h = h.rem_euclid(1.0);
    let i = (h * 6.0).floor();
    let f = h * 6.0 - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    match (i as i32).rem_euclid(6) {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

fn color32_to_rgb_f32(c: Color32) -> [f32; 3] {
    [
        f32::from(c.r()) / 255.0,
        f32::from(c.g()) / 255.0,
        f32::from(c.b()) / 255.0,
    ]
}

/// Tamaño lógico mínimo de ventana.
pub const MIN_WINDOW: Vec2 = vec2(1120.0, 700.0);
