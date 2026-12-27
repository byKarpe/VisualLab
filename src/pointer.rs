//! Seguimiento del puntero para los splats del fluido.
//!
//! Convierte el recorrido del ratón o del dedo en fuerzas de velocidad
//! (`delta * SPLAT_FORCE`, con la corrección de aspecto de
//! WebGL-Fluid-Simulation) y en el color del colorante.

/// Fuerza de los splats de velocidad (parámetro `SPLAT_FORCE` original).
pub const SPLAT_FORCE: f32 = 6000.0;

/// Un splat de fluido en coordenadas UV del lienzo (origen arriba-izquierda).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Splat {
    /// Posición horizontal normalizada.
    pub u: f32,
    /// Posición vertical normalizada.
    pub v: f32,
    /// Velocidad horizontal inyectada (unidades de fluido).
    pub dx: f32,
    /// Velocidad vertical inyectada (unidades de fluido).
    pub dy: f32,
    /// Color del colorante (ya escalado y multiplicado por la densidad).
    pub color: [f32; 3],
}

/// Estado del puntero entre fotogramas.
#[derive(Default)]
pub struct PointerTracker {
    last: Option<[f32; 2]>,
}

impl PointerTracker {
    /// Crea un rastreador vacío.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Corta el trazo actual (al salir de la vista previa o limpiar).
    pub fn reset(&mut self) {
        self.last = None;
    }

    /// Procesa la posición actual del puntero (`None` si no está activo).
    ///
    /// - Al pulsar (primer punto) emite un splat suave hacia arriba para que
    ///   un toque también deje una bocanada.
    /// - Al moverse emite un splat con la velocidad proporcional al
    ///   desplazamiento (`dx = delta_u * FORCE`, `dy = delta_v / aspecto * FORCE`).
    /// - Si el puntero está quieto no emite nada.
    pub fn sample(
        &mut self,
        point: Option<[f32; 2]>,
        color: [f32; 3],
        aspect: f32,
        out: &mut Vec<Splat>,
    ) {
        let Some([u, v]) = point else {
            self.last = None;
            return;
        };
        let aspect = if aspect.is_finite() && aspect > 0.0 {
            aspect
        } else {
            1.0
        };
        let Some(prev) = self.last else {
            out.push(Splat {
                u,
                v,
                dx: (u - 0.5) * 120.0,
                dy: -70.0,
                color,
            });
            self.last = Some([u, v]);
            return;
        };
        let du = u - prev[0];
        let dv = v - prev[1];
        self.last = Some([u, v]);
        if du.abs() < 1e-5 && dv.abs() < 1e-5 {
            return;
        }
        // correctDeltaX / correctDeltaY del original para aspecto > 1.
        let dx = if aspect < 1.0 { du * aspect } else { du };
        let dy = if aspect > 1.0 { dv / aspect } else { dv };
        out.push(Splat {
            u,
            v,
            dx: dx * SPLAT_FORCE,
            dy: dy * SPLAT_FORCE,
            color,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COLOR: [f32; 3] = [0.1, 0.2, 0.3];

    #[test]
    fn first_touch_emits_a_soft_puff() {
        let mut tracker = PointerTracker::new();
        let mut out = Vec::new();
        tracker.sample(Some([0.5, 0.5]), COLOR, 16.0 / 9.0, &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].u, 0.5);
        assert_eq!(out[0].v, 0.5);
        assert_eq!(out[0].color, COLOR);
        assert!(out[0].dy < 0.0);
    }

    #[test]
    fn move_scales_velocity_with_force_and_aspect() {
        let mut tracker = PointerTracker::new();
        let mut out = Vec::new();
        tracker.sample(Some([0.2, 0.5]), COLOR, 16.0 / 9.0, &mut out);
        out.clear();
        tracker.sample(Some([0.21, 0.5]), COLOR, 16.0 / 9.0, &mut out);
        assert_eq!(out.len(), 1);
        assert!((out[0].dx - 0.01 * SPLAT_FORCE).abs() < 1e-3);
        assert!(out[0].dy.abs() < 1e-6);

        out.clear();
        tracker.sample(
            Some([0.21, 0.5 + 9.0 / 1600.0]),
            COLOR,
            16.0 / 9.0,
            &mut out,
        );
        assert_eq!(out.len(), 1);
        let aspect = 16.0 / 9.0;
        assert!((out[0].dy - (9.0 / 1600.0 / aspect) * SPLAT_FORCE).abs() < 1e-2);
    }

    #[test]
    fn stationary_pointer_emits_nothing() {
        let mut tracker = PointerTracker::new();
        let mut out = Vec::new();
        tracker.sample(Some([0.3, 0.3]), COLOR, 1.0, &mut out);
        out.clear();
        tracker.sample(Some([0.3, 0.3]), COLOR, 1.0, &mut out);
        assert!(out.is_empty());
    }

    #[test]
    fn release_resets_so_next_touch_is_a_puff_again() {
        let mut tracker = PointerTracker::new();
        let mut out = Vec::new();
        tracker.sample(Some([0.1, 0.1]), COLOR, 1.0, &mut out);
        tracker.sample(Some([0.5, 0.5]), COLOR, 1.0, &mut out);
        tracker.sample(None, COLOR, 1.0, &mut out);
        out.clear();
        tracker.sample(Some([0.9, 0.9]), COLOR, 1.0, &mut out);
        assert_eq!(out.len(), 1);
        assert!(out[0].dy < 0.0);
        assert!((out[0].dx - (0.9 - 0.5) * 120.0).abs() < 1e-4);
    }
}
