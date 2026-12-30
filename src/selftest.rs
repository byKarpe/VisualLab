//! Autodiagnóstico sin ventana: renderiza la escena en GPU con la simulación de
//! fluidos, comprueba que los efectos modifican la imagen y guarda PNG de
//! muestra en `dist/`.

use crate::pointer::PointerTracker;
use crate::render::{FrameParams, Renderer};
use std::path::PathBuf;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;
const DT: f32 = 1.0 / 30.0;

/// Ejecuta el autodiagnóstico; devuelve el código de salida del proceso.
pub fn run() -> i32 {
    let Some((mut renderer, adapter)) = Renderer::headless() else {
        eprintln!("Visual Lab selftest: sin adaptador wgpu disponible");
        return 1;
    };
    println!("GPU: {adapter}");
    renderer.resize(WIDTH, HEIGHT);

    // Imagen sintética 256×256 con degradado de color.
    let mut image = image::RgbaImage::new(256, 256);
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        *pixel = image::Rgba([x as u8, y as u8, ((x + y) / 2) as u8, 255]);
    }
    renderer.set_source_image(&image);
    renderer.set_led_text("VISUAL LAB · NDI · RESOLUME");

    let params = FrameParams {
        pixel_size: 8.0,
        levels: 6.0,
        dither: true,
        hue_cycle: 0.2,
        fire_intensity: 0.7,
        fire_speed: 1.0,
        fire_palette: 0.0,
        half_life: 1.2,
        led_enabled: true,
        led_scroll_cells: 24.0,
        led_size: 14.0,
        led_color: [0.10, 0.85, 1.0],
        led_strip_width: crate::font::strip_columns("VISUAL LAB · NDI · RESOLUME") as f32,
        rain_intensity: 0.55,
        rain_speed: 1.0,
        rain_size: 14.0,
        rain_palette: 0.0,
        ..FrameParams::default()
    };

    // Trazo de fluido en diagonal con colores arcoíris, como el puntero real.
    renderer.clear_fluid();
    let mut tracker = PointerTracker::new();
    let mut splats = Vec::new();
    let aspect = WIDTH as f32 / HEIGHT as f32;
    for i in 0..40 {
        let t = i as f32 / 39.0;
        let x = 0.15 + 0.70 * t;
        let y = 0.55 + 0.20 * (t * std::f32::consts::TAU).sin();
        let hsv = hsv_to_rgb(t, 1.0, 1.0);
        let color = [hsv[0] * 0.15, hsv[1] * 0.15, hsv[2] * 0.15];
        splats.clear();
        tracker.sample(Some([x, y]), color, aspect, &mut splats);
        renderer.render(&params, i as f32 * DT, DT, &splats, 0.25);
    }
    renderer.render(&params, 1.5, DT, &[], 0.25);
    println!("Dye (media, max): {:?}", renderer.debug_dye_stats());
    let Some(scene) = renderer.readback() else {
        eprintln!("Visual Lab selftest: falló la lectura de la escena");
        return 1;
    };
    if scene.len() != (WIDTH * HEIGHT * 4) as usize {
        eprintln!("Visual Lab selftest: tamaño inesperado {}", scene.len());
        return 1;
    }
    let total = scene.len() / 4;
    let nonblack = count_bright(&scene);
    println!("Escena: {nonblack} de {total} píxeles con contenido");
    if nonblack < total / 2 {
        eprintln!("Visual Lab selftest: la escena quedó demasiado oscura");
        return 1;
    }

    // La misma escena sin fluido ni fuego debe ser distinta: los efectos actúan.
    renderer.clear_fluid();
    let plain = FrameParams {
        fire_intensity: 0.0,
        hue_cycle: 0.0,
        led_enabled: false,
        rain_intensity: 0.0,
        ..params.clone()
    };
    renderer.render(&plain, 1.6, DT, &[], 0.25);
    let Some(plain_scene) = renderer.readback() else {
        eprintln!("Visual Lab selftest: falló la lectura de la escena base");
        return 1;
    };
    let changed = count_changed(&scene, &plain_scene);
    println!("Efectos (fluido + fuego): {changed} píxeles modificados");
    if changed < 1000 {
        eprintln!("Visual Lab selftest: fluido y fuego no modifican la escena");
        return 1;
    }
    // El fluido por sí solo también debe dejar color.
    let fluid_only = FrameParams {
        fire_intensity: 0.0,
        hue_cycle: 0.0,
        led_enabled: false,
        rain_intensity: 0.0,
        ..params.clone()
    };
    let mut tracker2 = PointerTracker::new();
    for i in 0..30 {
        let t = i as f32 / 29.0;
        splats.clear();
        tracker2.sample(
            Some([0.2 + 0.6 * t, 0.5 + 0.12 * (t * 9.0).sin()]),
            [0.12, 0.05, 0.18],
            aspect,
            &mut splats,
        );
        renderer.render(&fluid_only, 2.0 + i as f32 * DT, DT, &splats, 0.25);
    }
    renderer.render(&fluid_only, 3.2, DT, &[], 0.25);
    let Some(fluid_scene) = renderer.readback() else {
        eprintln!("Visual Lab selftest: falló la lectura del fluido");
        return 1;
    };
    let fluid_changed = count_changed(&fluid_scene, &plain_scene);
    println!("Solo fluido: {fluid_changed} píxeles modificados");
    if fluid_changed < 500 {
        eprintln!("Visual Lab selftest: la simulación de fluidos no pinta nada");
        return 1;
    }

    // Fondo continuo sin imagen.
    renderer.clear_source_image();
    renderer.clear_fluid();
    let backdrop = FrameParams::default();
    renderer.render(&backdrop, 4.0, DT, &[], 0.25);
    let Some(backdrop_scene) = renderer.readback() else {
        eprintln!("Visual Lab selftest: falló la lectura del fondo");
        return 1;
    };
    let backdrop_nonblack = count_bright(&backdrop_scene);
    if backdrop_nonblack < total / 2 {
        eprintln!("Visual Lab selftest: el fondo continuo no se dibujó");
        return 1;
    }

    // Cartel LED + lluvia digital sobre el fondo continuo (sin fluido ni fuego).
    let overlays = FrameParams {
        led_enabled: true,
        led_scroll_cells: 12.0,
        led_size: 16.0,
        led_color: [0.10, 0.85, 1.0],
        led_strip_width: crate::font::strip_columns("VISUAL LAB · NDI · RESOLUME") as f32,
        rain_intensity: 0.75,
        rain_speed: 1.2,
        rain_size: 14.0,
        rain_palette: 0.0,
        ..FrameParams::default()
    };
    renderer.render(&overlays, 4.0, DT, &[], 0.25);
    let Some(overlays_scene) = renderer.readback() else {
        eprintln!("Visual Lab selftest: falló la lectura de cartel LED y lluvia");
        return 1;
    };
    let overlays_changed = count_changed(&overlays_scene, &backdrop_scene);
    println!("Cartel LED + lluvia: {overlays_changed} píxeles modificados");
    if overlays_changed < 1000 {
        eprintln!("Visual Lab selftest: cartel LED o lluvia no dibujan nada");
        return 1;
    }

    // Nuevos efectos: agua, burbujas, logo animado, texto neón, aurora y estrellas.
    let mut logo_img = image::RgbaImage::new(128, 128);
    for (x, y, pixel) in logo_img.enumerate_pixels_mut() {
        let dx = x as f32 - 64.0;
        let dy = y as f32 - 64.0;
        let d = (dx * dx + dy * dy).sqrt();
        if d < 54.0 {
            *pixel = image::Rgba([255, 80, 220, 255]);
        } else {
            *pixel = image::Rgba([0, 0, 0, 0]);
        }
    }
    renderer.set_logo_image(&logo_img);
    let nuevos_fx = FrameParams {
        water_intensity: 0.75,
        water_level: 0.65,
        bubbles_intensity: 0.85,
        aurora_intensity: 0.7,
        stars_intensity: 0.65,
        logo_enabled: true,
        logo_anim: 1.0,
        logo_scale: 0.45,
        led_enabled: true,
        text_style: 1.0,
        text_anim: 3.0,
        led_size: 16.0,
        led_color: [1.0, 0.3, 0.9],
        led_strip_width: crate::font::strip_columns("VISUAL LAB · NDI · RESOLUME") as f32,
        ..FrameParams::default()
    };
    renderer.render(&nuevos_fx, 4.5, DT, &[], 0.25);
    let Some(nuevos_fx_scene) = renderer.readback() else {
        eprintln!("Visual Lab selftest: falló la lectura de los nuevos efectos");
        return 1;
    };
    let nuevos_changed = count_changed(&nuevos_fx_scene, &backdrop_scene);
    println!(
        "Nuevos FX (agua, burbujas, logo, neón, aurora, estrellas): {nuevos_changed} píxeles modificados"
    );
    if nuevos_changed < 5000 {
        eprintln!("Visual Lab selftest: los nuevos efectos no modifican la escena");
        return 1;
    }
    renderer.clear_logo_image();

    // Diagnóstico: solo fluido sobre el fondo continuo (sin imagen ni fuego).
    renderer.clear_fluid();
    let mut tracker3 = PointerTracker::new();
    for i in 0..45 {
        let t = i as f32 / 44.0;
        let hsv = hsv_to_rgb(t, 1.0, 1.0);
        splats.clear();
        tracker3.sample(
            Some([0.15 + 0.70 * t, 0.5 + 0.18 * (t * 12.0).sin()]),
            [hsv[0] * 0.15, hsv[1] * 0.15, hsv[2] * 0.15],
            aspect,
            &mut splats,
        );
        renderer.render(&backdrop, 4.0 + i as f32 * DT, DT, &splats, 0.25);
    }
    renderer.render(&backdrop, 5.6, DT, &[], 0.25);
    let Some(fluid_backdrop) = renderer.readback() else {
        eprintln!("Visual Lab selftest: falló la lectura del fluido sobre fondo");
        return 1;
    };

    let dist = dist_dir();
    if let Err(error) = std::fs::create_dir_all(&dist) {
        eprintln!(
            "Visual Lab selftest: no se pudo crear {}: {error}",
            dist.display()
        );
        return 1;
    }
    let mut ok = true;
    for (name, bytes) in [
        ("selftest-escena.png", scene.as_slice()),
        ("selftest-fluido.png", fluid_scene.as_slice()),
        ("selftest-fluido-fondo.png", fluid_backdrop.as_slice()),
        ("selftest-cartel-lluvia.png", overlays_scene.as_slice()),
        ("selftest-nuevos-fx.png", nuevos_fx_scene.as_slice()),
        ("selftest-fondo.png", backdrop_scene.as_slice()),
    ] {
        let path = dist.join(name);
        match image::save_buffer(&path, bytes, WIDTH, HEIGHT, image::ExtendedColorType::Rgba8) {
            Ok(()) => println!("PNG: {}", path.display()),
            Err(error) => {
                eprintln!(
                    "Visual Lab selftest: no se pudo guardar {}: {error}",
                    path.display()
                );
                ok = false;
            }
        }
    }
    if ok {
        println!("Visual Lab selftest OK");
        0
    } else {
        1
    }
}

/// Cuenta píxeles RGBA con contenido visible (suma RGB > 24).
fn count_bright(pixels: &[u8]) -> usize {
    pixels
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]) > 24)
        .count()
}

/// Cuenta píxeles RGBA cuyo RGB difiere entre dos imágenes del mismo tamaño.
fn count_changed(a: &[u8], b: &[u8]) -> usize {
    a.as_chunks::<4>()
        .0
        .iter()
        .zip(b.as_chunks::<4>().0.iter())
        .filter(|(x, y)| x[..3] != y[..3])
        .count()
}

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

fn dist_dir() -> PathBuf {
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("dist")
}
