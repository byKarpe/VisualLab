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
use visual_lab::{APP_NAME, APP_VERSION, MIN_WINDOW, VisualLabApp};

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
    if args.iter().any(|arg| arg == "--version" || arg == "-V") {
        println!("{APP_NAME} {APP_VERSION}");
        return Ok(());
    }
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!(
            "{APP_NAME} {APP_VERSION}\n\n\
             Uso:\n  VisualLab.exe [imagen]\n  VisualLab.exe --selftest\n  VisualLab.exe --probe-ndi\n  VisualLab.exe --check-updates\n  VisualLab.exe --version\n  VisualLab.exe --help\n\n\
             Salida NDI: fuente «Visual Lab (PC)» · 30 fps · RGBA.\n\
             Interfaz en español con el estándar visual Mac Seamless de OSVJ.\n\
             Repositorio: {}",
            visual_lab::update::REPO_URL
        );
        return Ok(());
    }
    let image_arg = args
        .iter()
        .find(|arg| !arg.starts_with("--"))
        .map(PathBuf::from);

    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title(format!("{APP_NAME} {APP_VERSION}"))
        .with_app_id("visual-lab")
        .with_inner_size([1360.0, 860.0])
        .with_min_inner_size([MIN_WINDOW.x, MIN_WINDOW.y])
        .with_resizable(true);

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
            if let Some(path) = &image_arg {
                app.load_image_path(path);
            }
            Ok(Box::new(app))
        }),
    )
}
