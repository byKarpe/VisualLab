//! Punto de entrada de Visual Lab.
//!
//! Uso:
//!
//! ```text
//! VisualLab.exe                    abre la interfaz
//! VisualLab.exe imagen.png         abre la interfaz con una imagen cargada
//! VisualLab.exe --selftest         render de prueba en GPU sin ventana (PNG en dist/)
//! VisualLab.exe --probe-ndi        comprueba que el runtime NDI carga y crea la fuente
//! VisualLab.exe --help             muestra esta ayuda
//! ```

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::Arc;
use visual_lab::splash::SPLASH_SIZE;
use visual_lab::{APP_NAME, APP_VERSION, VisualLabApp};

const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

fn load_app_icon() -> Option<eframe::egui::IconData> {
    let img = image::load_from_memory(APP_ICON_PNG).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(eframe::egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--selftest") {
        std::process::exit(visual_lab::selftest::run());
    }
    if args.iter().any(|arg| arg == "--probe-ndi") {
        std::process::exit(visual_lab::ndi::probe());
    }
    if args.iter().any(|arg| arg == "--check-updates") {
        std::process::exit(visual_lab::update::probe());
    }
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!(
            "{APP_NAME} {APP_VERSION}\n\n\
             Uso / Usage:\n  VisualLab.exe [imagen] [--lang es|en]\n  VisualLab.exe --selftest\n  VisualLab.exe --probe-ndi\n  VisualLab.exe --check-updates\n  VisualLab.exe --help\n\n\
             byKarpe´s Projects · Open Source under MIT License.\n\
             Repositorio: {}",
            visual_lab::update::REPO_URL
        );
        return Ok(());
    }
    let mut lang_arg = None;
    let mut image_arg = None;
    let mut idx = 0;
    while idx < args.len() {
        let arg = &args[idx];
        if arg == "--lang" {
            if let Some(val) = args.get(idx + 1) {
                lang_arg = visual_lab::i18n::Language::from_arg(val);
            }
            idx += 2;
            continue;
        }
        if let Some(val) = arg.strip_prefix("--lang=") {
            lang_arg = visual_lab::i18n::Language::from_arg(val);
        } else if !arg.starts_with("--") && image_arg.is_none() {
            image_arg = Some(PathBuf::from(arg));
        }
        idx += 1;
    }

    // Arranca en tamaño compacto de Splash Screen centrado; al terminar,
    // VisualLabApp expande y abre la ventana principal completa.
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title(format!("{APP_NAME} {APP_VERSION}"))
        .with_app_id("visual-lab")
        .with_inner_size(SPLASH_SIZE)
        .with_resizable(false)
        .with_always_on_top();

    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    // Ventana Mac Seamless: sin barra de título separada y con transparencia
    // para el fondo continuo de borde a borde.
    #[cfg(target_os = "macos")]
    {
        viewport = viewport
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false)
            .with_transparent(true);
    }
    #[cfg(not(target_os = "macos"))]
    {
        viewport = viewport.with_decorations(false).with_transparent(true);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| {
            let mut app = VisualLabApp::new(cc);
            if let Some(lang) = lang_arg {
                app.set_language(lang);
            }
            if let Some(path) = &image_arg {
                app.load_image_path(path);
            }
            Ok(Box::new(app))
        }),
    )
}
