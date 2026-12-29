//! Estado de la aplicación e interfaz Mac Seamless (estándar visual de OSVJ).

use crate::font::strip_columns;
use crate::i18n::{self, Language, t};
use crate::ndi::{NDI_FPS, NdiFrame, NdiService, NdiStatus, SOURCE_NAME};
use crate::pointer::{PointerTracker, Splat};
use crate::render::{DEFAULT_CANVAS, FrameParams, Renderer};
use crate::theme;
use crate::update::{self, UpdateInfo, UpdateState};
use eframe::egui::{
    self, Align, Align2, CentralPanel, Color32, CornerRadius, FontId, Frame, Layout, Margin, Panel,
    Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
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

/// Color máximo de la imagen fuente antes de reducirla al subirla.
const MAX_SOURCE_SIDE: u32 = 2048;

/// Secciones de la barra lateral.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Imagen,
    PixelArt,
    Humo,
    Fuego,
    TextoLed,
    Lluvia,
    Salida,
}

impl Section {
    const ALL: [Self; 7] = [
        Self::Imagen,
        Self::PixelArt,
        Self::Humo,
        Self::Fuego,
        Self::TextoLed,
        Self::Lluvia,
        Self::Salida,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Imagen => t("Imagen"),
            Self::PixelArt => t("Píxel Art"),
            Self::Humo => t("Humo"),
            Self::Fuego => t("Fuego"),
            Self::TextoLed => t("Texto LED"),
            Self::Lluvia => t("Lluvia"),
            Self::Salida => t("Salida"),
        }
    }
}

/// Paleta de colores predefinidos para el humo.
///
/// El índice 0 es «Arcoíris» (el colorido del WebGL-Fluid-Simulation original).
const SMOKE_PRESETS: [(&str, [f32; 3]); 7] = [
    ("Arcoíris", [1.00, 0.00, 0.60]),
    ("Blanco", [0.92, 0.95, 1.00]),
    ("Cian", [0.10, 0.85, 1.00]),
    ("Magenta", [1.00, 0.20, 0.75]),
    ("Violeta", [0.62, 0.30, 1.00]),
    ("Naranja", [1.00, 0.50, 0.10]),
    ("Verde", [0.25, 1.00, 0.55]),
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

    section: Section,

    // Pixel art
    pixel_size: f32,
    levels: f32,
    dither: bool,
    hue_cycle: f32,

    // Humo
    smoke_color_idx: usize,
    brush_size: f32,
    smoke_density: f32,
    half_life: f32,
    follow_cursor: bool,

    // Fuego
    fire_intensity: f32,
    fire_speed: f32,
    fire_palette: usize,

    // Cartel LED
    text: String,
    text_speed: f32,
    text_size: f32,
    text_color_idx: usize,
    text_scroll_px: f32,
    last_text_sent: String,

    // Lluvia digital
    rain_intensity: f32,
    rain_speed: f32,
    rain_size: f32,
    rain_palette: usize,

    // Imagen
    has_image: bool,
    image_name: Option<String>,
    image_error: Option<String>,

    // Salida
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

    // Actualizaciones (GitHub Releases, mismo esquema que OSVJ)
    update_state: UpdateState,
    update_rx: Option<Receiver<Result<Option<UpdateInfo>, String>>>,
    update_auto_started: bool,
    check_updates_on_start: bool,
    language: Language,

    // Tiempo
    started: Instant,
    last_frame: Instant,
}

impl VisualLabApp {
    /// Crea la app a partir del contexto de eframe.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let language = i18n::initial_language();
        i18n::set_language(language);
        theme::apply(&cc.egui_ctx);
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
        Self {
            renderer,
            texture_id,
            egui_renderer,
            device,
            section: Section::Imagen,
            pixel_size: 8.0,
            levels: 8.0,
            dither: false,
            hue_cycle: 0.0,
            smoke_color_idx: 0,
            brush_size: BRUSH_FOR_DEFAULT_RADIUS,
            smoke_density: 0.9,
            half_life: 1.0,
            follow_cursor: false,
            fire_intensity: 0.0,
            fire_speed: 1.0,
            fire_palette: 0,
            text: t("VISUAL LAB · NDI · RESOLUME").to_owned(),
            text_speed: 90.0,
            text_size: 14.0,
            text_color_idx: 2,
            text_scroll_px: 0.0,
            last_text_sent: String::new(),
            rain_intensity: 0.0,
            rain_speed: 1.0,
            rain_size: 14.0,
            rain_palette: 0,
            has_image: false,
            image_name: None,
            image_error: None,
            resolution: DEFAULT_CANVAS,
            pending_resize: None,
            pointer_sample: None,
            pointer_tracker: PointerTracker::new(),
            splats: Vec::with_capacity(16),
            pending_clear_trail: false,
            ndi: None,
            ndi_enabled: false,
            last_ndi: now.checked_sub(Duration::from_secs(1)).unwrap_or(now),
            update_state: UpdateState::Idle,
            update_rx: None,
            update_auto_started: false,
            check_updates_on_start: update::load_check_on_start(),
            language,
            started: now,
            last_frame: now,
        }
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
            half_life: self.half_life,
            led_enabled: !self.text.trim().is_empty(),
            led_scroll_cells: if self.text_size > 0.0 {
                self.text_scroll_px / self.text_size
            } else {
                0.0
            },
            led_size: self.text_size,
            led_color: self.led_color(time),
            led_strip_width: strip_columns(&self.text) as f32,
            rain_intensity: self.rain_intensity,
            rain_speed: self.rain_speed,
            rain_size: self.rain_size,
            rain_palette: self.rain_palette as f32,
        }
    }

    /// Color del cartel LED: «Arcoíris» recorre el tono; el resto usa el color plano.
    fn led_color(&self, time: f32) -> [f32; 3] {
        if self.text_color_idx == 0 {
            hsv_to_rgb(time * 0.16, 1.0, 1.0)
        } else {
            SMOKE_PRESETS[self.text_color_idx].1
        }
    }

    /// Color del colorante para este fotograma (escalado como el original).
    ///
    /// «Arcoíris» recorre el tono con el tiempo; el resto usa el color elegido.
    /// El multiplicador 0.15 replica `generateColor()` de WebGL-Fluid-Simulation
    /// y la densidad del humo lo refuerza o atenúa.
    fn smoke_dye_color(&self, time: f32) -> [f32; 3] {
        let base = if self.smoke_color_idx == 0 {
            hsv_to_rgb(time * 0.16, 1.0, 1.0)
        } else {
            SMOKE_PRESETS[self.smoke_color_idx].1
        };
        let gain = 0.15 * self.smoke_density;
        [base[0] * gain, base[1] * gain, base[2] * gain]
    }

    /// Carga una imagen desde una ruta (argumento de línea de comandos).
    pub fn load_image_path(&mut self, path: &Path) {
        self.load_image(path);
    }

    fn pick_image(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(
                t("Imágenes"),
                &[t("png"), t("jpg"), t("jpeg"), t("webp"), t("bmp")],
            )
            .pick_file()
        {
            self.load_image(&path);
        }
    }

    fn load_image(&mut self, path: &Path) {
        self.image_error = None;
        match image::open(path) {
            Ok(decoded) => {
                let mut rgba = decoded.to_rgba8();
                let (w, h) = rgba.dimensions();
                if w > MAX_SOURCE_SIDE || h > MAX_SOURCE_SIDE {
                    let scale = MAX_SOURCE_SIDE as f32 / w.max(h) as f32;
                    let nw = ((w as f32 * scale).round() as u32).max(1);
                    let nh = ((h as f32 * scale).round() as u32).max(1);
                    rgba = image::imageops::resize(
                        &rgba,
                        nw,
                        nh,
                        image::imageops::FilterType::Triangle,
                    );
                }
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.set_source_image(&rgba);
                }
                self.has_image = true;
                self.image_name = path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned());
                self.section = Section::PixelArt;
            }
            Err(error) => {
                self.image_error = Some(crate::trf!("No se pudo abrir la imagen: {error}"));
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

    fn ndi_line(&self) -> (String, Color32) {
        match &self.ndi {
            None => (t("NDI: detenido").to_owned(), theme::TEXT_FAINT),
            Some(service) => match service.status() {
                NdiStatus::Starting => (t("NDI: iniciando…").to_owned(), theme::YELLOW),
                NdiStatus::Running {
                    source,
                    connections,
                } => {
                    let receivers = if connections == 1 {
                        t("1 receptor").to_owned()
                    } else {
                        crate::trf!("{connections} receptores")
                    };
                    (
                        crate::trf!("NDI: emitiendo · {source} · {receivers}"),
                        theme::GREEN,
                    )
                }
                NdiStatus::Error(error) => (crate::trf!("NDI: no disponible · {error}"), RED_SOFT),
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
}

/// Rojo suave para errores, legible sobre el vidrio oscuro.
const RED_SOFT: Color32 = Color32::from_rgb(255, 130, 130);

impl eframe::App for VisualLabApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = Instant::now();
        let dt = now
            .duration_since(self.last_frame)
            .as_secs_f32()
            .clamp(0.001, 0.1);
        self.last_frame = now;
        self.poll_updates();
        if self.check_updates_on_start
            && !self.update_auto_started
            && now.duration_since(self.started) >= Duration::from_secs(3)
        {
            self.update_auto_started = true;
            self.start_update_check();
        }

        theme::draw_seamless_background(ui.painter(), ui.max_rect());
        theme::handle_window_resize(ui);

        // Franja superior integrada de 44 px con semáforos (Windows) y arrastre.
        Panel::top(t("franja-titulo"))
            .exact_size(theme::TITLEBAR_HEIGHT)
            .resizable(false)
            .frame(Frame::NONE)
            .show(ui, |ui| {
                theme::titlebar_drag_area(ui, APP_NAME);
            });

        // Barra de estado inferior.
        Panel::bottom(t("estado"))
            .exact_size(26.0)
            .resizable(false)
            .frame(Frame::NONE.inner_margin(Margin::symmetric(12, 2)))
            .show(ui, |ui| self.status_bar(ui));

        // Barra lateral de iconos de 68 px.
        Panel::left(t("lateral"))
            .resizable(false)
            .exact_size(theme::SIDEBAR_WIDTH)
            .frame(Frame::NONE.inner_margin(Margin::symmetric(0, 10)))
            .show(ui, |ui| self.sidebar(ui));

        // Panel de controles a la derecha.
        Panel::right(t("controles"))
            .resizable(false)
            .exact_size(336.0)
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
    }
}

impl VisualLabApp {
    /// Cambia el idioma de la interfaz y lo guarda en ajustes.
    fn set_language(&mut self, lang: Language) {
        if self.language == lang {
            return;
        }
        self.language = lang;
        i18n::set_language(lang);
        if let Err(error) = i18n::save_language(lang) {
            self.update_state = UpdateState::Error(error);
        }
    }

    fn status_bar(&mut self, ui: &mut Ui) {
        let (text, color) = self.ndi_line();
        let compact = if text.chars().count() > 110 {
            let cut: String = text.chars().take(107).collect();
            crate::trf!("{cut}…")
        } else {
            text
        };
        let mut chosen_language = None;
        ui.horizontal_centered(|ui| {
            let (dot_rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
            ui.painter().circle_filled(dot_rect.center(), 3.5, color);
            ui.label(RichText::new(compact).size(11.0).color(theme::TEXT_DIM));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(crate::trf!(
                        "v{} · {}×{} · {} fps",
                        APP_VERSION,
                        self.resolution.0,
                        self.resolution.1,
                        NDI_FPS
                    ))
                    .size(11.0)
                    .color(theme::TEXT_FAINT),
                );
                if let UpdateState::Available(info) = &self.update_state {
                    let label = crate::trf!("Actualización v{}", info.version);
                    if theme::pill_button(ui, &label).clicked() {
                        let url = info
                            .download_url
                            .clone()
                            .unwrap_or_else(|| info.url.clone());
                        let _ = update::open_url(&url);
                    }
                }
                if let Some(lang) = language_selector(ui) {
                    chosen_language = Some(lang);
                }
            });
        });
        if let Some(lang) = chosen_language {
            self.set_language(lang);
        }
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 6.0);
            for section in Section::ALL {
                if rail_item(ui, section, self.section == section) {
                    self.section = section;
                }
            }
        });
    }

    fn controls_panel(&mut self, ui: &mut Ui) {
        match self.section {
            Section::Imagen => self.section_imagen(ui),
            Section::PixelArt => self.section_pixel_art(ui),
            Section::Humo => self.section_humo(ui),
            Section::Fuego => self.section_fuego(ui),
            Section::TextoLed => self.section_texto_led(ui),
            Section::Lluvia => self.section_lluvia(ui),
            Section::Salida => self.section_salida(ui),
        }
    }

    fn section_texto_led(&mut self, ui: &mut Ui) {
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(t("Cartel LED")));
            ui.add_space(4.0);
            ui.add(
                egui::TextEdit::singleline(&mut self.text)
                    .hint_text(t("Escribe el texto…"))
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(t(
                    "Se muestra en mayúsculas; los acentos se simplifican a su letra base.",
                ))
                .size(11.0)
                .color(theme::TEXT_FAINT),
            );
            ui.add_space(8.0);
            ui.add(
                egui::Slider::new(&mut self.text_speed, -300.0..=300.0)
                    .step_by(5.0)
                    .fixed_decimals(0)
                    .text(t("Velocidad (px/s)")),
            );
            ui.add(
                egui::Slider::new(&mut self.text_size, 4.0..=28.0)
                    .step_by(1.0)
                    .fixed_decimals(0)
                    .text(t("Tamaño LED")),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(t("El texto se desplaza en bucle como un cartel LED. Velocidad negativa lo mueve al revés; 0 lo deja fijo. Texto vacío lo apaga."))
                    .size(11.0)
                    .color(theme::TEXT_FAINT),
            );
        });
        ui.add_space(10.0);
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(t("Color del cartel")));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for (index, (name, rgb)) in SMOKE_PRESETS.iter().enumerate() {
                    if color_chip(ui, *rgb, self.text_color_idx == index, t(name), index == 0) {
                        self.text_color_idx = index;
                    }
                }
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(t(SMOKE_PRESETS[self.text_color_idx].0))
                    .size(12.0)
                    .color(theme::TEXT_DIM),
            );
        });
    }

    fn section_lluvia(&mut self, ui: &mut Ui) {
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(t("Lluvia digital")));
            ui.add_space(4.0);
            ui.add(
                egui::Slider::new(&mut self.rain_intensity, 0.0..=1.0)
                    .fixed_decimals(2)
                    .text(t("Intensidad")),
            );
            ui.add(
                egui::Slider::new(&mut self.rain_speed, 0.2..=3.0)
                    .fixed_decimals(2)
                    .text(t("Velocidad")),
            );
            ui.add(
                egui::Slider::new(&mut self.rain_size, 6.0..=28.0)
                    .step_by(1.0)
                    .fixed_decimals(0)
                    .text(t("Tamaño")),
            );
            ui.add_space(8.0);
            ui.label(theme::section(t("Paleta")));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for (index, name) in [t("Verde"), t("Cian"), t("Magenta")].iter().enumerate() {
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
            ui.add_space(8.0);
            ui.label(
                RichText::new(t("Columnas de glifos que caen con cabeza brillante sobre la escena, estilo Matrix. Intensidad 0 la apaga."))
                    .size(11.0)
                    .color(theme::TEXT_FAINT),
            );
        });
    }

    fn section_imagen(&mut self, ui: &mut Ui) {
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(t("Imagen de entrada")));
            ui.add_space(4.0);
            if self.has_image {
                ui.label(
                    RichText::new(self.image_name.as_deref().unwrap_or(t("Imagen cargada")))
                        .size(13.0)
                        .color(theme::TEXT),
                );
                ui.label(
                    RichText::new(t(
                        "El fondo se convierte en pixel art en la pestaña Píxel Art.",
                    ))
                    .size(11.0)
                    .color(theme::TEXT_DIM),
                );
            } else {
                ui.label(
                    RichText::new(t("Sin imagen: se muestra el fondo continuo de Visual Lab."))
                        .size(12.0)
                        .color(theme::TEXT_DIM),
                );
            }
            ui.add_space(10.0);
            if theme::primary_action_button(ui, t("Cargar imagen…")).clicked() {
                self.pick_image();
            }
            ui.add_space(6.0);
            if self.has_image && theme::pill_button(ui, t("Quitar imagen")).clicked() {
                self.clear_image();
            }
            if let Some(error) = &self.image_error {
                ui.add_space(6.0);
                ui.label(RichText::new(error).size(11.0).color(RED_SOFT));
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new(t("Formatos: PNG, JPG, WebP y BMP."))
                    .size(11.0)
                    .color(theme::TEXT_FAINT),
            );
        });
        ui.add_space(10.0);
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(t("Cómo se usa")));
            ui.add_space(4.0);
            for line in [
                t("1. Carga una imagen para convertirla en pixel art."),
                t("2. Ajusta píxel, colores y trama en Píxel Art."),
                t("3. Pinta humo con el ratón en la vista previa."),
                t("4. Añade fuego si quieres y elige la resolución."),
                t("5. En Resolume, elige la fuente NDI «Visual Lab (PC)»."),
            ] {
                ui.label(RichText::new(line).size(11.5).color(theme::TEXT_DIM));
            }
        });
    }

    fn section_pixel_art(&mut self, ui: &mut Ui) {
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(t("Pixel art")));
            ui.add_space(4.0);
            if !self.has_image {
                ui.label(
                    RichText::new(t(
                        "Carga una imagen en la pestaña Imagen para activar el pixel art.",
                    ))
                    .size(11.5)
                    .color(theme::TEXT_DIM),
                );
                ui.add_space(8.0);
            }
            ui.add(
                egui::Slider::new(&mut self.pixel_size, 1.0..=32.0)
                    .step_by(1.0)
                    .fixed_decimals(0)
                    .text(t("Píxel")),
            );
            ui.add(
                egui::Slider::new(&mut self.levels, 2.0..=16.0)
                    .step_by(1.0)
                    .fixed_decimals(0)
                    .text(t("Colores")),
            );
            ui.add(
                egui::Slider::new(&mut self.hue_cycle, 0.0..=1.0)
                    .fixed_decimals(2)
                    .text(t("Ciclo de color")),
            );
            ui.add_space(6.0);
            ui.checkbox(&mut self.dither, t("Trama Bayer (dither)"));
            ui.add_space(8.0);
            ui.label(
                RichText::new(t("Píxel = tamaño de cada bloque en píxeles de salida. Colores = niveles por canal."))
                    .size(11.0)
                    .color(theme::TEXT_FAINT),
            );
        });
        ui.add_space(10.0);
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(t("Vista rápida")));
            ui.add_space(4.0);
            ui.label(
                RichText::new(crate::trf!(
                    "Bloque de {} px · {} niveles{}",
                    self.pixel_size as i32,
                    self.levels as i32,
                    if self.dither {
                        t(" · trama activa")
                    } else {
                        t("")
                    }
                ))
                .size(11.5)
                .color(theme::TEXT_DIM),
            );
        });
    }

    fn section_humo(&mut self, ui: &mut Ui) {
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(t("Color del humo")));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for (index, (name, rgb)) in SMOKE_PRESETS.iter().enumerate() {
                    if color_chip(ui, *rgb, self.smoke_color_idx == index, t(name), index == 0) {
                        self.smoke_color_idx = index;
                    }
                }
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(t(SMOKE_PRESETS[self.smoke_color_idx].0))
                    .size(12.0)
                    .color(theme::TEXT_DIM),
            );
        });
        ui.add_space(10.0);
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(t("Pincel")));
            ui.add_space(4.0);
            ui.add(
                egui::Slider::new(&mut self.brush_size, 8.0..=120.0)
                    .step_by(1.0)
                    .fixed_decimals(0)
                    .text(t("Tamaño")),
            );
            ui.add(
                egui::Slider::new(&mut self.smoke_density, 0.2..=1.5)
                    .fixed_decimals(2)
                    .text(t("Densidad")),
            );
            ui.add(
                egui::Slider::new(&mut self.half_life, 0.4..=4.0)
                    .fixed_decimals(1)
                    .text(t("Duración (s)")),
            );
            ui.add_space(8.0);
            let follow_text = if self.follow_cursor {
                t("Seguir cursor: Sí")
            } else {
                t("Seguir cursor: No")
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
            ui.add_space(6.0);
            if theme::pill_button(ui, t("Limpiar humo")).clicked() {
                self.pending_clear_trail = true;
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new(t("Arrastra sobre la vista previa: el fluido sigue el movimiento y se arremolina como en WebGL-Fluid-Simulation. Con «Seguir cursor» acompaña al ratón sin pulsar."))
                    .size(11.0)
                    .color(theme::TEXT_FAINT),
            );
        });
    }

    fn section_fuego(&mut self, ui: &mut Ui) {
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(t("Fuego procedural")));
            ui.add_space(4.0);
            ui.add(
                egui::Slider::new(&mut self.fire_intensity, 0.0..=1.0)
                    .fixed_decimals(2)
                    .text(t("Intensidad")),
            );
            ui.add(
                egui::Slider::new(&mut self.fire_speed, 0.2..=3.0)
                    .fixed_decimals(2)
                    .text(t("Velocidad")),
            );
            ui.add_space(8.0);
            ui.label(theme::section(t("Paleta")));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for (index, name) in [t("Clásico"), t("Verde"), t("Azul")].iter().enumerate() {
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
                RichText::new(t("El fuego sube desde el borde inferior y se suma sobre el pixel art o el fondo."))
                    .size(11.0)
                    .color(theme::TEXT_FAINT),
            );
        });
    }

    fn section_salida(&mut self, ui: &mut Ui) {
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(t("Resolución de salida")));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for (w, h) in RESOLUTIONS {
                    let label = crate::trf!("{w}×{h}");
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
            ui.add_space(8.0);
            ui.label(
                RichText::new(crate::trf!("Salida constante a {NDI_FPS} fps."))
                    .size(11.0)
                    .color(theme::TEXT_FAINT),
            );
        });
        ui.add_space(10.0);
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(t("Salida NDI")));
            ui.add_space(4.0);
            let (text, color) = self.ndi_line();
            ui.label(RichText::new(text).size(12.0).color(color));
            ui.add_space(8.0);
            let label = if self.ndi_enabled {
                t("Detener NDI")
            } else {
                t("Iniciar NDI")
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
                RichText::new(crate::trf!(
                    "En Resolume Arena abre una fuente NDI y elige «{SOURCE_NAME}». El PC tiene que estar en la misma red que el equipo con Resolume."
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
        let available = match &self.update_state {
            UpdateState::Available(info) => Some(info.clone()),
            _ => None,
        };
        let checking = matches!(self.update_state, UpdateState::Checking);
        let (status_text, status_color) = match &self.update_state {
            UpdateState::Idle => (t("Sin comprobar todavía.").to_owned(), theme::TEXT_FAINT),
            UpdateState::Checking => (t("Buscando actualizaciones…").to_owned(), theme::YELLOW),
            UpdateState::UpToDate => (
                t("Tenés la última versión publicada.").to_owned(),
                theme::GREEN,
            ),
            UpdateState::Error(error) => (crate::trf!("No se pudo comprobar: {error}"), RED_SOFT),
            UpdateState::Available(info) => (
                crate::trf!("Nueva versión v{} disponible", info.version),
                theme::TEXT,
            ),
        };
        let notes = available
            .as_ref()
            .map(|info| info.notes.lines().take(4).collect::<Vec<_>>().join(t(" ")))
            .unwrap_or_default();
        theme::glass_card(ui, Color32::TRANSPARENT, |ui| {
            ui.label(theme::section(t("Actualizaciones")));
            ui.add_space(4.0);
            ui.label(
                RichText::new(crate::trf!("Versión actual: v{APP_VERSION}"))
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
                    if theme::primary_action_button(ui, &crate::trf!("Descargar v{}", info.version))
                        .clicked()
                    {
                        let url = info
                            .download_url
                            .clone()
                            .unwrap_or_else(|| info.url.clone());
                        if let Err(error) = update::open_url(&url) {
                            self.update_state = UpdateState::Error(error);
                        }
                    }
                    if theme::pill_button(ui, t("Ver release")).clicked() {
                        let _ = update::open_url(&info.url);
                    }
                } else if theme::pill_button(
                    ui,
                    if checking {
                        t("Buscando…")
                    } else {
                        t("Buscar actualizaciones")
                    },
                )
                .clicked()
                    && !checking
                {
                    self.start_update_check();
                }
            });
            ui.add_space(8.0);
            let mut auto_check = self.check_updates_on_start;
            if ui
                .checkbox(&mut auto_check, t("Buscar actualizaciones al iniciar"))
                .changed()
            {
                self.check_updates_on_start = auto_check;
                if let Err(error) = update::save_check_on_start(auto_check) {
                    self.update_state = UpdateState::Error(error);
                }
            }
            ui.label(
                RichText::new(t("La descarga se abre en el navegador (sin autoinstalación) y solo se aceptan enlaces del repositorio oficial."))
                    .size(11.0)
                    .color(theme::TEXT_FAINT),
            );
        });
    }

    fn preview_panel(&mut self, ui: &mut Ui) {
        let avail = ui.available_size();
        let hint_h = 22.0;
        let max_w = (avail.x - 28.0).max(160.0);
        let max_h = (avail.y - 28.0 - hint_h).max(90.0);
        let scale = (max_w / 16.0).min(max_h / 9.0);
        let size = vec2((16.0 * scale).floor(), (9.0 * scale).floor());
        let top_pad = ((avail.y - hint_h - size.y) * 0.42).max(0.0);
        ui.add_space(top_pad);

        let mut pointer_sample = None;
        ui.vertical_centered(|ui| {
            match (self.texture_id, &self.renderer) {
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
                    let hit = ui.interact(
                        rect,
                        ui.scope_id().with(t("vista-previa")),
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
                _ => {
                    // Sin GPU: aviso legible con el mismo lenguaje visual.
                    let _ = ui.allocate_ui_with_layout(
                        size,
                        Layout::centered_and_justified(egui::Direction::TopDown),
                        |ui| {
                            ui.label(
                                RichText::new(t(
                                    "No hay GPU disponible para renderizar la vista previa.",
                                ))
                                .size(13.0)
                                .color(theme::TEXT_DIM),
                            );
                        },
                    );
                }
            }
        });

        let hint = match self.section {
            Section::Humo => t("Arrastra sobre la vista previa para pintar humo"),
            Section::Imagen if !self.has_image => t("Carga una imagen para empezar"),
            Section::TextoLed => t("Escribe en el panel para ver el cartel LED deslizante"),
            Section::Lluvia => t("Sube la intensidad para activar la lluvia digital"),
            _ => t("La vista previa muestra exactamente lo que sale por NDI"),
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
        }

        if self.pending_clear_trail {
            if let Some(renderer) = self.renderer.as_mut() {
                renderer.clear_fluid();
            }
            self.pointer_tracker.reset();
            self.pending_clear_trail = false;
        }

        let time = now.duration_since(self.started).as_secs_f32();

        // Sincroniza la tira de texto LED solo cuando cambia el texto.
        if self.text != self.last_text_sent {
            if let Some(renderer) = self.renderer.as_mut() {
                renderer.set_led_text(&self.text);
            }
            self.last_text_sent = self.text.clone();
        }
        let strip_px = strip_columns(&self.text) as f32 * self.text_size;
        if strip_px > 0.0 {
            self.text_scroll_px = (self.text_scroll_px + self.text_speed * dt).rem_euclid(strip_px);
        } else {
            self.text_scroll_px = 0.0;
        }

        let params = self.frame_params(time);
        let aspect = self.resolution.0 as f32 / self.resolution.1 as f32;
        let dye_color = self.smoke_dye_color(time);
        self.splats.clear();
        let sample = self.pointer_sample.take();
        self.pointer_tracker
            .sample(sample, dye_color, aspect, &mut self.splats);
        let radius = SPLAT_RADIUS_DEFAULT * (self.brush_size / BRUSH_FOR_DEFAULT_RADIUS);

        let Some(renderer) = self.renderer.as_mut() else {
            ctx.request_repaint();
            return;
        };
        renderer.render(&params, time, dt, &self.splats, radius);

        if self.ndi_enabled
            && now.duration_since(self.last_ndi) >= Duration::from_secs_f32(1.0 / NDI_FPS as f32)
        {
            self.last_ndi = now;
            if let Some(bytes) = renderer.readback() {
                let (width, height) = renderer.canvas_size();
                if let Some(service) = &self.ndi {
                    service.try_send(NdiFrame {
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

/// Dibuja un ítem de la barra lateral (contenedor de 14 px, glow `#C04BFF`).
fn rail_item(ui: &mut Ui, section: Section, active: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(52.0, 54.0), Sense::click());
    let id = egui::Id::unique((t("rail-item"), section.label()));
    let t = ui.ctx().animate_bool_with_time(id, response.hovered(), 0.2);
    let radius = CornerRadius::same(14);
    if active {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            radius,
            Stroke::new(5.0, Color32::from_rgba_unmultiplied(0xC0, 0x4B, 0xFF, 36)),
            StrokeKind::Outside,
        );
        ui.painter().rect(
            rect,
            radius,
            Color32::from_rgba_unmultiplied(0x7C, 0x2A, 0xE8, 120),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xC0, 0x4B, 0xFF, 170)),
            StrokeKind::Inside,
        );
        let bar = Rect::from_center_size(pos2(rect.left() + 2.0, rect.center().y), vec2(3.0, 18.0));
        ui.painter().rect_filled(
            bar.expand(2.0),
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(0xC0, 0x4B, 0xFF, 60),
        );
        ui.painter()
            .rect_filled(bar, CornerRadius::same(4), theme::ORANGE);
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
        pos2(rect.center().x, rect.top() + 21.0),
        section,
        fg,
    );
    ui.painter().text(
        pos2(rect.center().x, rect.bottom() - 11.0),
        Align2::CENTER_CENTER,
        section.label(),
        FontId::proportional(8.5),
        if active {
            theme::TEXT
        } else {
            theme::TEXT_FAINT
        },
    );
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), section.label())
    });
    response.on_hover_text(section.label()).clicked()
}

/// Iconos vectoriales sencillos para la barra lateral.
fn paint_rail_icon(painter: &egui::Painter, c: Pos2, section: Section, color: Color32) {
    let stroke = Stroke::new(1.5, color);
    match section {
        Section::Imagen => {
            let rect = Rect::from_center_size(c, vec2(17.0, 13.0));
            painter.rect_stroke(rect, CornerRadius::same(3), stroke, StrokeKind::Inside);
            painter.circle_filled(pos2(c.x - 4.0, c.y - 3.0), 1.6, color);
            painter.add(egui::Shape::line(
                vec![
                    pos2(rect.left() + 2.5, rect.bottom() - 2.5),
                    pos2(c.x - 1.5, c.y + 1.5),
                    pos2(c.x + 2.0, c.y + 3.5),
                    pos2(rect.right() - 2.5, rect.bottom() - 2.5),
                ],
                stroke,
            ));
        }
        Section::PixelArt => {
            let cell = 4.5;
            for (ix, iy, filled) in [
                (0, 0, true),
                (1, 0, false),
                (2, 0, true),
                (0, 1, false),
                (1, 1, true),
                (2, 1, false),
                (0, 2, true),
                (1, 2, false),
                (2, 2, true),
            ] {
                let center = pos2(
                    c.x + (ix as f32 - 1.0) * cell * 1.35,
                    c.y + (iy as f32 - 1.0) * cell * 1.35,
                );
                let rect = Rect::from_center_size(center, vec2(cell, cell));
                if filled {
                    painter.rect_filled(rect, CornerRadius::same(1), color);
                } else {
                    painter.rect_stroke(rect, CornerRadius::same(1), stroke, StrokeKind::Inside);
                }
            }
        }
        Section::Humo => {
            for offset in [-5.0_f32, 0.0, 5.0] {
                let mut points = Vec::with_capacity(12);
                for step in 0..=10 {
                    let t = step as f32 / 10.0;
                    let x = c.x - 8.0 + 16.0 * t;
                    let y = c.y + offset + (t * std::f32::consts::TAU * 1.2).sin() * 2.2;
                    points.push(pos2(x, y));
                }
                painter.add(egui::Shape::line(points, stroke));
            }
        }
        Section::Fuego => {
            let flame = vec![
                pos2(c.x, c.y - 9.0),
                pos2(c.x + 5.0, c.y - 1.0),
                pos2(c.x + 6.0, c.y + 5.0),
                pos2(c.x + 2.5, c.y + 8.0),
                pos2(c.x - 2.5, c.y + 8.0),
                pos2(c.x - 6.0, c.y + 5.0),
                pos2(c.x - 5.0, c.y - 1.0),
                pos2(c.x, c.y - 9.0),
            ];
            painter.add(egui::Shape::line(flame, stroke));
            painter.add(egui::Shape::line(
                vec![
                    pos2(c.x, c.y + 1.0),
                    pos2(c.x + 2.5, c.y + 5.0),
                    pos2(c.x, c.y + 6.5),
                    pos2(c.x - 2.5, c.y + 5.0),
                    pos2(c.x, c.y + 1.0),
                ],
                Stroke::new(1.2, color),
            ));
        }
        Section::TextoLed => {
            // Matriz de LEDs 5×5 con una "T" encendida.
            let cell = 3.2_f32;
            for row in 0..5 {
                for col in 0..5 {
                    let lit = row == 0 || col == 2;
                    let center = pos2(
                        c.x + (col as f32 - 2.0) * cell,
                        c.y + (row as f32 - 2.0) * cell,
                    );
                    let rect = Rect::from_center_size(center, vec2(2.2, 2.2));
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
        Section::Lluvia => {
            // Tres columnas de glifos cayendo con distinta longitud.
            let columns = [(-5.5_f32, 6), (0.0, 9), (5.5, 4)];
            for (offset_x, lit_rows) in columns {
                for row in 0..5 {
                    let center = pos2(c.x + offset_x, c.y - 6.0 + row as f32 * 3.2);
                    let rect = Rect::from_center_size(center, vec2(2.4, 2.2));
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
        Section::Salida => {
            let screen = Rect::from_center_size(pos2(c.x, c.y - 1.0), vec2(17.0, 12.0));
            painter.rect_stroke(screen, CornerRadius::same(3), stroke, StrokeKind::Inside);
            painter.line_segment([pos2(c.x, screen.bottom()), pos2(c.x, c.y + 8.0)], stroke);
            painter.line_segment(
                [pos2(c.x - 5.0, c.y + 8.0), pos2(c.x + 5.0, c.y + 8.0)],
                stroke,
            );
            for radius in [3.0_f32, 6.0_f32] {
                let arc: Vec<Pos2> = (0..=8)
                    .map(|step| {
                        let angle = -0.9 + 1.8 * step as f32 / 8.0;
                        pos2(c.x + radius * angle.sin(), c.y - 2.0 - radius * angle.cos())
                    })
                    .collect();
                painter.add(egui::Shape::line(arc, Stroke::new(1.2, color)));
            }
        }
    }
}

/// Muestra de color circular para elegir el tono del humo.
fn language_selector(ui: &mut Ui) -> Option<Language> {
    let mut selected = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
        for lang in [Language::Es, Language::En] {
            let active = i18n::language() == lang;
            let text = RichText::new(lang.badge())
                .size(10.5)
                .strong()
                .color(if active {
                    Color32::WHITE
                } else {
                    theme::TEXT_DIM
                });
            let button = egui::Button::new(text)
                .fill(if active {
                    theme::ORANGE
                } else {
                    Color32::from_rgba_unmultiplied(255, 255, 255, 12)
                })
                .corner_radius(11);
            if ui.add(button).on_hover_text("Idioma / Language").clicked() {
                selected = Some(lang);
            }
        }
    });
    selected
}

fn color_chip(ui: &mut Ui, rgb: [f32; 3], active: bool, name: &str, rainbow: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
    let center = rect.center();
    if active {
        ui.painter()
            .circle_stroke(center, 15.5, Stroke::new(2.0, theme::ORANGE));
    } else if response.hovered() {
        ui.painter()
            .circle_stroke(center, 15.0, Stroke::new(1.0, theme::GLASS_BORDER));
    }
    if rainbow {
        paint_rainbow_disc(ui.painter(), center, 11.0);
    } else {
        let color = Color32::from_rgb(
            (rgb[0] * 255.0).round() as u8,
            (rgb[1] * 255.0).round() as u8,
            (rgb[2] * 255.0).round() as u8,
        );
        ui.painter().circle_filled(center, 11.0, color);
    }
    if active {
        ui.painter().circle_stroke(
            center,
            11.0,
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

/// Tamaño lógico mínimo de ventana.
pub const MIN_WINDOW: Vec2 = vec2(1120.0, 700.0);
