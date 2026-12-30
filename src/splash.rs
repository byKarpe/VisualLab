//! Pantalla de inicio (Splash Screen) animada con el logo de Visual Lab,
//! créditos de byKarpe´s Projects y licencia MIT.

use crate::i18n::{Language, tr};
use crate::theme;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Order, Painter, Pos2, Rect, Sense, Stroke,
    StrokeKind, pos2, vec2,
};
use std::time::Instant;

/// Tamaño de la ventana independiente de Splash Screen antes de abrir la app.
pub const SPLASH_SIZE: [f32; 2] = [460.0, 360.0];

/// Duración total de la pantalla de inicio en segundos.
const SPLASH_DURATION: f32 = 2.6;
/// Duración del fundido de entrada.
const FADE_IN: f32 = 0.45;
/// Duración del fundido de salida.
const FADE_OUT: f32 = 0.50;

/// Estado de la pantalla de inicio.
pub struct SplashState {
    started: Instant,
    dismissed: bool,
}

impl SplashState {
    /// Inicia el splash screen en el instante actual.
    #[must_use]
    pub fn new() -> Self {
        Self {
            started: Instant::now(),
            dismissed: false,
        }
    }

    /// Reinicia el splash screen (útil para previsualizarlo desde ajustes).
    pub fn restart(&mut self) {
        self.started = Instant::now();
        self.dismissed = false;
    }

    /// Indica si el splash sigue visible.
    #[must_use]
    pub fn is_active(&self) -> bool {
        !self.dismissed && self.started.elapsed().as_secs_f32() < SPLASH_DURATION
    }

    /// Dibuja la ventana independiente de Splash Screen antes de abrir la app.
    ///
    /// Devuelve `true` cuando el splash ha terminado o el usuario lo cierra.
    pub fn show_standalone(&mut self, ui: &mut egui::Ui, version: &str, lang: Language) -> bool {
        if self.dismissed {
            return true;
        }
        let elapsed = self.started.elapsed().as_secs_f32();
        if elapsed >= SPLASH_DURATION {
            self.dismissed = true;
            return true;
        }
        let alpha = if elapsed < FADE_IN {
            smoothstep(0.0, FADE_IN, elapsed)
        } else if elapsed > SPLASH_DURATION - FADE_OUT {
            1.0 - smoothstep(SPLASH_DURATION - FADE_OUT, SPLASH_DURATION, elapsed)
        } else {
            1.0
        };
        let progress = (elapsed / SPLASH_DURATION).clamp(0.0, 1.0);
        let rect = ui.max_rect();
        let response = ui.interact(
            rect,
            ui.scope_id().with("splash-standalone-hit"),
            Sense::click(),
        );
        if response.clicked()
            || ui.input(|i| {
                i.key_pressed(egui::Key::Escape)
                    || i.key_pressed(egui::Key::Space)
                    || i.key_pressed(egui::Key::Enter)
            })
        {
            self.dismissed = true;
            return true;
        }
        paint_splash_card(
            ui.painter(),
            rect.shrink(10.0),
            version,
            lang,
            elapsed,
            alpha,
            progress,
        );
        false
    }

    /// Dibuja el splash screen como superposición (para previsualizar desde ajustes).
    pub fn show(&mut self, ctx: &egui::Context, version: &str, lang: Language) {
        if self.dismissed {
            return;
        }
        let elapsed = self.started.elapsed().as_secs_f32();
        if elapsed >= SPLASH_DURATION {
            self.dismissed = true;
            return;
        }

        let alpha = if elapsed < FADE_IN {
            smoothstep(0.0, FADE_IN, elapsed)
        } else if elapsed > SPLASH_DURATION - FADE_OUT {
            1.0 - smoothstep(SPLASH_DURATION - FADE_OUT, SPLASH_DURATION, elapsed)
        } else {
            1.0
        };

        let progress = (elapsed / SPLASH_DURATION).clamp(0.0, 1.0);
        let screen = ctx.viewport_rect();
        let pal = theme::active_palette();

        egui::Area::new(egui::Id::unique("visual-lab-splash-overlay"))
            .order(Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (rect, response) = ui.allocate_exact_size(screen.size(), Sense::click());
                if response.clicked()
                    || ui.input(|i| {
                        i.key_pressed(egui::Key::Escape)
                            || i.key_pressed(egui::Key::Space)
                            || i.key_pressed(egui::Key::Enter)
                    })
                {
                    self.dismissed = true;
                    return;
                }

                let painter = ui.painter();
                let [br, bg, bb, _] = pal.backdrop_top.to_srgba_unmultiplied();
                painter.rect_filled(
                    rect,
                    CornerRadius::same(theme::CARD_RADIUS),
                    Color32::from_rgba_unmultiplied(br, bg, bb, (242.0 * alpha) as u8),
                );
                let card_rect = Rect::from_center_size(rect.center(), vec2(430.0, 340.0));
                paint_splash_card(painter, card_rect, version, lang, elapsed, alpha, progress);
            });
    }
}

fn paint_splash_card(
    painter: &Painter,
    card_rect: Rect,
    version: &str,
    lang: Language,
    elapsed: f32,
    alpha: f32,
    progress: f32,
) {
    let pal = theme::active_palette();
    let [br, bg, bb, _] = pal.backdrop_mid.to_srgba_unmultiplied();
    let [ar, ag, ab, _] = pal.accent.to_srgba_unmultiplied();

    painter.rect_stroke(
        card_rect.expand(4.0),
        CornerRadius::same(24),
        Stroke::new(
            8.0,
            Color32::from_rgba_unmultiplied(ar, ag, ab, (36.0 * alpha) as u8),
        ),
        StrokeKind::Outside,
    );
    painter.rect(
        card_rect,
        CornerRadius::same(22),
        Color32::from_rgba_unmultiplied(br, bg, bb, (246.0 * alpha) as u8),
        Stroke::new(
            1.2,
            Color32::from_rgba_unmultiplied(255, 255, 255, (56.0 * alpha) as u8),
        ),
        StrokeKind::Inside,
    );

    // Logo nuevo de Visual Lab centrado arriba.
    let logo_center = pos2(card_rect.center().x, card_rect.top() + 102.0);
    paint_brand_logo(painter, logo_center, 52.0, elapsed, alpha);

    // Nombre: Visual Lab
    painter.text(
        pos2(card_rect.center().x, card_rect.top() + 186.0),
        Align2::CENTER_CENTER,
        "Visual Lab",
        FontId::proportional(30.0),
        Color32::from_rgba_unmultiplied(255, 255, 255, (255.0 * alpha) as u8),
    );

    // Subtítulo: byKarpe´s Projects
    painter.text(
        pos2(card_rect.center().x, card_rect.top() + 220.0),
        Align2::CENTER_CENTER,
        "byKarpe´s Projects",
        FontId::proportional(14.5),
        Color32::from_rgba_unmultiplied(ar, ag, ab, (245.0 * alpha) as u8),
    );

    // Licencia: Open Source under MIT License.
    painter.text(
        pos2(card_rect.center().x, card_rect.top() + 246.0),
        Align2::CENTER_CENTER,
        "Open Source under MIT License.",
        FontId::proportional(11.5),
        Color32::from_rgba_unmultiplied(200, 191, 224, (225.0 * alpha) as u8),
    );

    // Barra de progreso animada + versión.
    let bar_w = 240.0;
    let bar_h = 4.0;
    let bar_rect = Rect::from_center_size(
        pos2(card_rect.center().x, card_rect.bottom() - 46.0),
        vec2(bar_w, bar_h),
    );
    painter.rect_filled(
        bar_rect,
        CornerRadius::same(2),
        Color32::from_rgba_unmultiplied(255, 255, 255, (34.0 * alpha) as u8),
    );
    let fill_rect = Rect::from_min_size(bar_rect.min, vec2(bar_w * progress, bar_h));
    painter.rect_filled(
        fill_rect,
        CornerRadius::same(2),
        Color32::from_rgba_unmultiplied(ar, ag, ab, (235.0 * alpha) as u8),
    );

    let footer = format!(
        "v{version} · {}",
        tr(
            lang,
            "Haz clic para continuar",
            "Click anywhere to continue"
        )
    );
    painter.text(
        pos2(card_rect.center().x, card_rect.bottom() - 22.0),
        Align2::CENTER_CENTER,
        footer,
        FontId::proportional(10.0),
        Color32::from_rgba_unmultiplied(150, 140, 180, (190.0 * alpha) as u8),
    );
}

impl Default for SplashState {
    fn default() -> Self {
        Self::new()
    }
}

/// Dibuja el logotipo vectorial de Visual Lab (prisma luminoso + "V" óptica + órbita).
pub fn paint_brand_logo(painter: &Painter, center: Pos2, radius: f32, time: f32, alpha: f32) {
    let pal = theme::active_palette();
    let [sr, sg, sb, _] = pal.accent_start.to_srgba_unmultiplied();
    let [er, eg, eb, _] = pal.accent_end.to_srgba_unmultiplied();
    let [ar, ag, ab, _] = pal.accent.to_srgba_unmultiplied();

    let pulse = 1.0 + 0.04 * (time * 3.2).sin();
    let r = radius * pulse;

    // Halos concéntricos de brillo.
    painter.circle_filled(
        center,
        r * 1.18,
        Color32::from_rgba_unmultiplied(ar, ag, ab, (26.0 * alpha) as u8),
    );
    painter.circle_filled(
        center,
        r * 0.94,
        Color32::from_rgba_unmultiplied(er, eg, eb, (46.0 * alpha) as u8),
    );

    // Hexágono exterior (prisma óptico).
    let mut hex = Vec::with_capacity(7);
    for i in 0..=6 {
        let angle = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * (i as f32) / 6.0;
        hex.push(center + vec2(angle.cos(), angle.sin()) * r);
    }
    painter.add(egui::Shape::convex_polygon(
        hex[..6].to_vec(),
        Color32::from_rgba_unmultiplied(18, 12, 38, (220.0 * alpha) as u8),
        Stroke::new(
            2.4,
            Color32::from_rgba_unmultiplied(sr, sg, sb, (240.0 * alpha) as u8),
        ),
    ));

    // Arco orbital giratorio.
    let orbit_r = r * 0.76;
    let start_a = time * 1.3;
    let arc_pts: Vec<Pos2> = (0..=18)
        .map(|i| {
            let a = start_a + (i as f32 / 18.0) * std::f32::consts::PI * 1.15;
            center + vec2(a.cos(), a.sin()) * orbit_r
        })
        .collect();
    painter.add(egui::Shape::line(
        arc_pts,
        Stroke::new(
            2.0,
            Color32::from_rgba_unmultiplied(er, eg, eb, (210.0 * alpha) as u8),
        ),
    ));

    // Estilizada "V" de Visual Lab con haces cruzados.
    let v_left = pos2(center.x - r * 0.40, center.y - r * 0.30);
    let v_bottom = pos2(center.x, center.y + r * 0.42);
    let v_right = pos2(center.x + r * 0.40, center.y - r * 0.30);
    let v_mid_l = pos2(center.x - r * 0.16, center.y - r * 0.30);
    let v_mid_r = pos2(center.x + r * 0.16, center.y - r * 0.30);

    painter.line_segment(
        [v_left, v_bottom],
        Stroke::new(
            5.0,
            Color32::from_rgba_unmultiplied(sr, sg, sb, (255.0 * alpha) as u8),
        ),
    );
    painter.line_segment(
        [v_right, v_bottom],
        Stroke::new(
            5.0,
            Color32::from_rgba_unmultiplied(ar, ag, ab, (255.0 * alpha) as u8),
        ),
    );
    painter.line_segment(
        [v_mid_l, v_bottom],
        Stroke::new(
            2.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, (210.0 * alpha) as u8),
        ),
    );
    painter.line_segment(
        [v_mid_r, v_bottom],
        Stroke::new(
            2.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, (210.0 * alpha) as u8),
        ),
    );

    // Núcleo luminoso superior central (representando el proyector/haz).
    let orb = pos2(center.x, center.y - r * 0.16);
    painter.circle_filled(
        orb,
        r * 0.12,
        Color32::from_rgba_unmultiplied(255, 255, 255, (245.0 * alpha) as u8),
    );
    painter.circle_stroke(
        orb,
        r * 0.21,
        Stroke::new(
            1.4,
            Color32::from_rgba_unmultiplied(sr, sg, sb, (190.0 * alpha) as u8),
        ),
    );
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
