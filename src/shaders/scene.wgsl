// Escena compuesta: pixel art + aurora/estrellas + agua + fuego con chispas +
// humo de colores (fluido 2D) + burbujas iridiscentes + animaciones de logo +
// generador de textos (LED / Neon / Titulo / Onda / Glitch) + lluvia digital +
// caleidoscopio opcional.

struct Params {
    // 0: ancho, alto, tiempo (s), 1 si hay imagen de fondo
    canvas: vec4<f32>,
    // 1: tamano de pixel, niveles de color, trama (0/1), ciclo de color
    pixel: vec4<f32>,
    // 2: intensidad fuego, velocidad, paleta (0 clasico, 1 verde, 2 azul, 3 violeta), chispas (0..1)
    fire: vec4<f32>,
    // 3: ancho imagen, alto imagen, aspecto imagen, segmentos caleidoscopio (0 = apagado)
    image: vec4<f32>,
    // 4: texto activo (0/1), desplazamiento en celdas, tamano de celda en px, estilo (0 LED, 1 Neon, 2 Titulo, 3 Onda, 4 Glitch)
    led_a: vec4<f32>,
    // 5: texto color rgb, ancho de la tira en celdas
    led_b: vec4<f32>,
    // 6: texto pos_y (0..1), banda oscura (0/1), animacion (0 deslizar, 1 fijo, 2 pulso, 3 onda, 4 rebote), brillo/glow
    led_c: vec4<f32>,
    // 7: lluvia digital: intensidad, velocidad, tamano de celda en px, paleta (0 verde, 1 cian, 2 magenta)
    rain: vec4<f32>,
    // 8: burbujas: intensidad, densidad, velocidad, tamano
    bubbles: vec4<f32>,
    // 9: burbujas: paleta (0 iridiscente, 1 cian, 2 magenta, 3 dorado, 4 arcoiris), reservado x3
    bubbles_b: vec4<f32>,
    // 10: agua: intensidad, velocidad, escala de ondas, refraccion
    water: vec4<f32>,
    // 11: agua: paleta (0 oceano, 1 turquesa, 2 neon, 3 cristal), nivel (0.2..1.0), reservado x2
    water_b: vec4<f32>,
    // 12: logo: activo (0/1), escala, velocidad, animacion (0 fijo, 1 pulso, 2 flotar, 3 rotar2d, 4 giro3d, 5 rebote, 6 glitch)
    logo_a: vec4<f32>,
    // 13: logo: pos_x, pos_y, opacidad, aspecto (w/h)
    logo_b: vec4<f32>,
    // 14: extra: aurora intensidad, aurora velocidad, aurora paleta (0 boreal, 1 synthwave, 2 solar), estrellas intensidad
    extra_a: vec4<f32>,
    // 15: extra: estrellas velocidad, estrellas paleta (0 blanco, 1 cian, 2 arcoiris), brillo logo (0..1), reservado
    extra_b: vec4<f32>,
};

@group(0) @binding(0) var source_tex: texture_2d<f32>;
@group(0) @binding(1) var source_sampler: sampler;
@group(0) @binding(2) var dye_tex: texture_2d<f32>;
@group(0) @binding(3) var dye_sampler: sampler;
@group(0) @binding(4) var<uniform> u: Params;
@group(0) @binding(5) var led_tex: texture_2d<f32>;
@group(0) @binding(6) var logo_tex: texture_2d<f32>;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VsOut {
    var points = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    var out: VsOut;
    out.pos = vec4<f32>(points[index], 0.0, 1.0);
    return out;
}

fn hash(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn hash2(p: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(hash(p), hash(p + vec2<f32>(37.2, 17.9)));
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    let a = hash(i);
    let b = hash(i + vec2<f32>(1.0, 0.0));
    let c = hash(i + vec2<f32>(0.0, 1.0));
    let d = hash(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, w.x), mix(c, d, w.x), w.y);
}

fn fbm(p_in: vec2<f32>) -> f32 {
    var p = p_in;
    var value = 0.0;
    var amp = 0.5;
    for (var i = 0; i < 5; i += 1) {
        value += amp * noise(p);
        p = p * 2.03 + vec2<f32>(17.3, 9.1);
        amp *= 0.5;
    }
    return value;
}

fn bayer4(p: vec2<i32>) -> f32 {
    let x = p.x & 3;
    let y = p.y & 3;
    let m = array<f32, 16>(
        0.0, 8.0, 2.0, 10.0,
        12.0, 4.0, 14.0, 6.0,
        3.0, 11.0, 1.0, 9.0,
        15.0, 7.0, 13.0, 5.0,
    );
    return (m[y * 4 + x] + 0.5) / 16.0;
}

fn rgb2hsv(c: vec3<f32>) -> vec3<f32> {
    let mx = max(c.r, max(c.g, c.b));
    let mn = min(c.r, min(c.g, c.b));
    let d = mx - mn;
    var h = 0.0;
    if (d > 1e-5) {
        if (mx == c.r) {
            h = (c.g - c.b) / d + select(0.0, 6.0, c.g < c.b);
        } else if (mx == c.g) {
            h = (c.b - c.r) / d + 2.0;
        } else {
            h = (c.r - c.g) / d + 4.0;
        }
        h = h / 6.0;
    }
    let s = select(0.0, d / max(mx, 1e-5), mx > 1e-5);
    return vec3<f32>(h, s, mx);
}

fn hsv2rgb(c: vec3<f32>) -> vec3<f32> {
    let k = vec3<f32>(1.0, 2.0 / 3.0, 1.0 / 3.0);
    let p = abs(fract(vec3<f32>(c.x) + k) * 6.0 - 3.0);
    return c.z * mix(vec3<f32>(1.0), clamp(p - 1.0, vec3<f32>(0.0), vec3<f32>(1.0)), c.y);
}

/// Transformacion caleidoscopio opcional sobre coordenadas UV.
fn apply_kaleidoscope(uv: vec2<f32>, aspect: f32, segments: f32, time: f32) -> vec2<f32> {
    if (segments < 2.5) {
        return uv;
    }
    let centered = vec2<f32>((uv.x - 0.5) * aspect, uv.y - 0.5);
    let r = length(centered);
    let tau = 6.2831853;
    let sector = tau / segments;
    var angle = atan2(centered.y, centered.x) + time * 0.12;
    angle = ((angle % sector) + sector) % sector;
    if (angle > sector * 0.5) {
        angle = sector - angle;
    }
    let mapped = vec2<f32>(cos(angle) * r / aspect, sin(angle) * r) + vec2<f32>(0.5);
    return clamp(mapped, vec2<f32>(0.0), vec2<f32>(1.0));
}

/// Fondo continuo adaptado al tema activo.
fn backdrop(uv: vec2<f32>, aspect: f32, time: f32) -> vec3<f32> {
    let top = u.bubbles_b.yzw;
    let bottom = vec3<f32>(u.water_b.z, u.water_b.w, u.extra_b.w);
    var c = mix(top, bottom, smoothstep(0.0, 1.0, uv.y));
    let halo_col = mix(bottom, vec3<f32>(1.0), 0.25);
    let p1 = vec2<f32>((uv.x - 0.62) * aspect, uv.y - 0.42);
    c += halo_col * 0.20 * (1.0 - smoothstep(0.0, 0.55, length(p1)));
    let p2 = vec2<f32>((uv.x - 0.22) * aspect, uv.y - 0.72);
    c += halo_col * 0.14 * (1.0 - smoothstep(0.0, 0.50, length(p2)));
    c *= 0.98 + 0.02 * sin(time * 0.5);
    return c;
}

/// Aurora boreal / ondas de plasma.
fn aurora_overlay(uv: vec2<f32>, aspect: f32, time: f32, intensity: f32, speed: f32, palette: f32) -> vec3<f32> {
    let tt = time * max(speed, 0.05);
    let x = uv.x * aspect;
    var acc = vec3<f32>(0.0);
    for (var i = 0; i < 3; i += 1) {
        let fi = f32(i);
        let wave = sin(x * (1.8 + fi * 0.7) + tt * (0.6 + fi * 0.25) + fbm(vec2<f32>(x * 1.4, tt * 0.22 + fi * 3.1)) * 2.4);
        let band_y = 0.32 + fi * 0.16 + wave * 0.11;
        let dist = abs(uv.y - band_y);
        let curtain = exp(-dist * (7.5 - fi * 1.2)) * (0.65 + 0.35 * sin(x * 4.0 - tt * 1.1 + fi));
        var col = vec3<f32>(0.15, 0.95, 0.65);
        if (palette < 0.5) {
            col = mix(vec3<f32>(0.10, 0.95, 0.58), vec3<f32>(0.42, 0.28, 1.0), fi * 0.45 + uv.x * 0.2);
        } else if (palette < 1.5) {
            col = mix(vec3<f32>(1.0, 0.16, 0.68), vec3<f32>(0.12, 0.85, 1.0), fi * 0.45 + 0.15 * sin(tt + x));
        } else {
            col = mix(vec3<f32>(1.0, 0.52, 0.12), vec3<f32>(1.0, 0.15, 0.48), fi * 0.45);
        }
        acc += col * curtain * (0.55 - fi * 0.10);
    }
    return acc * intensity;
}

/// Tunel estelar / warp 3D.
fn stars_overlay(uv: vec2<f32>, aspect: f32, time: f32, intensity: f32, speed: f32, palette: f32) -> vec3<f32> {
    let p = vec2<f32>((uv.x - 0.5) * aspect, uv.y - 0.5);
    let tt = time * max(speed, 0.05) * 0.75;
    var acc = vec3<f32>(0.0);
    for (var layer = 0; layer < 3; layer += 1) {
        let fl = f32(layer);
        let depth = fract(tt * 0.45 + fl / 3.0);
        let scale = mix(18.0, 1.2, depth);
        let fade = smoothstep(0.0, 0.25, depth) * (1.0 - smoothstep(0.75, 1.0, depth));
        let gp = p * scale + vec2<f32>(fl * 13.7, fl * 7.3);
        let id = floor(gp);
        let f = fract(gp) - vec2<f32>(0.5);
        let rnd = hash2(id + vec2<f32>(fl * 29.0, 3.0));
        let offset = (rnd - vec2<f32>(0.5)) * 0.7;
        let d = length(f - offset);
        let size = 0.03 + 0.05 * hash(id + vec2<f32>(9.1, fl));
        let star = smoothstep(size, 0.0, d) + exp(-d * 18.0) * 0.35;
        var col = vec3<f32>(0.95, 0.97, 1.0);
        if (palette > 0.5 && palette < 1.5) {
            col = mix(vec3<f32>(0.20, 0.85, 1.0), vec3<f32>(0.85, 0.96, 1.0), rnd.x);
        } else if (palette >= 1.5) {
            col = hsv2rgb(vec3<f32>(fract(rnd.x + time * 0.08), 0.75, 1.0));
        }
        acc += col * star * fade;
    }
    return acc * intensity * 1.15;
}

/// Causticas y ondas de agua procedurales.
fn water_caustics(p: vec2<f32>, time: f32) -> f32 {
    var uv = p;
    var acc = 0.0;
    for (var i = 0; i < 3; i += 1) {
        let fi = f32(i) + 1.0;
        let t = time * (0.45 + fi * 0.14);
        let w = sin(uv.x * 3.1 + t + cos(uv.y * 2.7 - t * 0.8))
              + cos(uv.y * 3.5 - t * 1.1 + sin(uv.x * 2.9 + t * 0.7));
        acc += exp(-abs(w) * 2.4) / fi;
        uv = vec2<f32>(uv.x * 1.35 - uv.y * 0.65, uv.x * 0.65 + uv.y * 1.35) + vec2<f32>(1.7, -2.3);
    }
    return clamp(acc * 0.72, 0.0, 1.4);
}

fn water_palette_color(kind: f32) -> vec3<f32> {
    if (kind < 0.5) {
        return vec3<f32>(0.06, 0.42, 0.78);
    }
    if (kind < 1.5) {
        return vec3<f32>(0.05, 0.78, 0.72);
    }
    if (kind < 2.5) {
        return vec3<f32>(0.18, 0.55, 1.00);
    }
    return vec3<f32>(0.72, 0.88, 1.00);
}

fn fire_palette(heat: f32, kind: f32) -> vec3<f32> {
    let t = clamp(heat, 0.0, 1.0);
    if (kind < 0.5) {
        let a = mix(vec3<f32>(0.0, 0.0, 0.0), vec3<f32>(0.40, 0.02, 0.0), smoothstep(0.0, 0.3, t));
        let b = mix(a, vec3<f32>(1.0, 0.28, 0.02), smoothstep(0.25, 0.6, t));
        let c = mix(b, vec3<f32>(1.0, 0.78, 0.15), smoothstep(0.55, 0.85, t));
        return mix(c, vec3<f32>(1.0, 0.97, 0.85), smoothstep(0.85, 1.0, t));
    }
    if (kind < 1.5) {
        let a = mix(vec3<f32>(0.0, 0.02, 0.02), vec3<f32>(0.0, 0.35, 0.16), smoothstep(0.0, 0.35, t));
        let b = mix(a, vec3<f32>(0.25, 0.95, 0.35), smoothstep(0.3, 0.7, t));
        let c = mix(b, vec3<f32>(0.80, 1.0, 0.65), smoothstep(0.65, 0.9, t));
        return mix(c, vec3<f32>(0.95, 1.0, 0.92), smoothstep(0.9, 1.0, t));
    }
    if (kind < 2.5) {
        let a = mix(vec3<f32>(0.0, 0.0, 0.05), vec3<f32>(0.05, 0.12, 0.65), smoothstep(0.0, 0.35, t));
        let b = mix(a, vec3<f32>(0.10, 0.50, 1.0), smoothstep(0.3, 0.7, t));
        let c = mix(b, vec3<f32>(0.55, 0.85, 1.0), smoothstep(0.65, 0.9, t));
        return mix(c, vec3<f32>(0.95, 0.98, 1.0), smoothstep(0.9, 1.0, t));
    }
    let a = mix(vec3<f32>(0.02, 0.0, 0.06), vec3<f32>(0.42, 0.05, 0.65), smoothstep(0.0, 0.35, t));
    let b = mix(a, vec3<f32>(0.85, 0.22, 0.95), smoothstep(0.3, 0.7, t));
    let c = mix(b, vec3<f32>(1.0, 0.65, 0.95), smoothstep(0.65, 0.9, t));
    return mix(c, vec3<f32>(1.0, 0.96, 1.0), smoothstep(0.9, 1.0, t));
}

fn fire_sparks(uv: vec2<f32>, aspect: f32, time: f32, speed: f32, kind: f32) -> vec3<f32> {
    let tt = time * max(speed, 0.1);
    let cols = 22.0;
    let rows = 14.0;
    let gp = vec2<f32>(uv.x * aspect * cols, (1.0 - uv.y) * rows - tt * 3.2);
    let id = floor(gp);
    let f = fract(gp) - vec2<f32>(0.5);
    let rnd = hash2(id);
    if (rnd.x < 0.65) {
        return vec3<f32>(0.0);
    }
    let sway = sin(tt * 3.0 + rnd.y * 25.0) * 0.28;
    let pos = f - vec2<f32>(sway, (rnd.y - 0.5) * 0.5);
    let d = length(pos);
    let glow = smoothstep(0.14, 0.0, d) + exp(-d * 14.0) * 0.45;
    let height_fade = smoothstep(0.0, 0.15, 1.0 - uv.y) * (1.0 - smoothstep(0.45, 0.95, 1.0 - uv.y));
    return fire_palette(0.85, kind) * glow * height_fade;
}

fn fire_overlay(uv: vec2<f32>, aspect: f32, time: f32, intensity: f32, speed: f32, kind: f32, sparks: f32) -> vec3<f32> {
    let x = uv.x * aspect;
    let y = 1.0 - uv.y;
    let tt = time * max(speed, 0.05);
    let n1 = fbm(vec2<f32>(x * 2.8, y * 2.0 + tt * 0.55));
    let n2 = fbm(vec2<f32>(x * 5.2 + n1 * 1.6, y * 3.2 - tt * 1.25));
    let reach = 0.62 * intensity;
    let top = reach * (0.45 + 0.55 * n2);
    let body = 1.0 - smoothstep(0.0, max(top, 0.001), y);
    let heat = clamp(body * (0.55 + 0.45 * n1) * (1.15 - y * 0.55), 0.0, 1.0);
    let shape = smoothstep(0.03, 0.35, heat);
    var col = fire_palette(clamp(heat * 1.15, 0.0, 1.0), kind) * shape * (0.45 + 0.40 * intensity);
    if (sparks > 0.01) {
        col += fire_sparks(uv, aspect, time, speed, kind) * sparks * intensity;
    }
    return col;
}

/// Burbujas iridiscentes que ascienden por la escena.
fn bubbles_overlay(
    uv: vec2<f32>,
    aspect: f32,
    time: f32,
    intensity: f32,
    density: f32,
    speed: f32,
    size_scale: f32,
    palette: f32,
) -> vec3<f32> {
    let tt = time * max(speed, 0.05);
    var acc = vec3<f32>(0.0);
    let dens = clamp(density, 0.2, 2.0);
    for (var layer = 0; layer < 3; layer += 1) {
        let fl = f32(layer);
        let grid = (4.5 + fl * 3.0) * dens;
        let layer_speed = (0.28 + fl * 0.14) * tt;
        let p = vec2<f32>(uv.x * aspect * grid, uv.y * grid + layer_speed);
        let id = floor(p);
        let f = fract(p) - vec2<f32>(0.5);
        let rnd = hash2(id + vec2<f32>(fl * 41.3, 19.7));
        let rnd2 = hash(id + vec2<f32>(7.1, fl * 13.5));
        if (rnd2 < 0.32) {
            continue;
        }
        let sway = sin(tt * (1.2 + rnd.x * 1.5) + rnd.y * 6.283) * 0.18;
        let center = vec2<f32>((rnd.x - 0.5) * 0.38 + sway, (rnd.y - 0.5) * 0.36);
        let radius = (0.14 + 0.16 * rnd2) * clamp(size_scale, 0.4, 2.2) * (1.05 - fl * 0.15);
        let d = length(f - center);
        if (d < radius * 1.15) {
            let norm_d = d / max(radius, 0.001);
            let inside = 1.0 - smoothstep(0.92, 1.03, norm_d);
            let rim = pow(clamp(norm_d, 0.0, 1.0), 3.2) * inside;
            let outer_glow = exp(-abs(norm_d - 0.96) * 14.0) * 0.35;
            // Brillo especular superior-izquierdo
            let spec_pos = (f - center) / max(radius, 0.001) - vec2<f32>(-0.34, -0.34);
            let spec = exp(-dot(spec_pos, spec_pos) * 26.0) * inside;
            let spec2_pos = (f - center) / max(radius, 0.001) - vec2<f32>(0.32, 0.36);
            let spec2 = exp(-dot(spec2_pos, spec2_pos) * 42.0) * 0.35 * inside;
            let angle = atan2(f.y - center.y, f.x - center.x);
            var tint = hsv2rgb(vec3<f32>(fract(angle / 6.283 + norm_d * 0.65 + time * 0.18 + rnd.x), 0.72, 1.0));
            if (palette > 0.5 && palette < 1.5) {
                tint = mix(vec3<f32>(0.10, 0.88, 1.0), vec3<f32>(0.65, 0.96, 1.0), norm_d);
            } else if (palette >= 1.5 && palette < 2.5) {
                tint = mix(vec3<f32>(1.0, 0.22, 0.78), vec3<f32>(0.68, 0.35, 1.0), norm_d);
            } else if (palette >= 2.5 && palette < 3.5) {
                tint = mix(vec3<f32>(1.0, 0.76, 0.20), vec3<f32>(1.0, 0.94, 0.65), norm_d);
            } else if (palette >= 3.5) {
                tint = hsv2rgb(vec3<f32>(fract(rnd.x + time * 0.22), 0.9, 1.0));
            }
            let body = tint * (0.14 * inside + 0.95 * rim + outer_glow)
                     + vec3<f32>(1.0) * (spec * 0.95 + spec2);
            acc += body * (1.0 - fl * 0.16);
        }
    }
    return acc * intensity;
}

/// Evalua el logo animado con soporte de alfa (PNG transparente).
fn sample_animated_logo(uv: vec2<f32>, aspect: f32, time: f32) -> vec4<f32> {
    let base_scale = max(u.logo_a.y, 0.05);
    let speed = max(u.logo_a.z, 0.05);
    let anim = u.logo_a.w;
    let logo_aspect = max(u.logo_b.w, 0.05);
    let tt = time * speed;

    var center = u.logo_b.xy;
    var scale = base_scale;
    var rot = 0.0;
    var flip_x = 1.0;

    // 1: Pulso / Latido
    if (anim > 0.5 && anim < 1.5) {
        let beat = pow(0.5 + 0.5 * sin(tt * 3.8), 2.0);
        scale *= 1.0 + 0.16 * beat;
    }
    // 2: Flotar
    else if (anim >= 1.5 && anim < 2.5) {
        center.y += sin(tt * 1.9) * 0.055;
        center.x += cos(tt * 1.1) * 0.025;
        rot = sin(tt * 1.3) * 0.06;
    }
    // 3: Rotar 2D
    else if (anim >= 2.5 && anim < 3.5) {
        rot = tt * 1.25;
    }
    // 4: Giro 3D horizontal
    else if (anim >= 3.5 && anim < 4.5) {
        let c = cos(tt * 1.6);
        flip_x = select(min(c, -0.04), max(c, 0.04), c >= 0.0);
    }
    // 5: Rebote DVD
    else if (anim >= 4.5 && anim < 5.5) {
        let half_h = scale * 0.42;
        let half_w = (half_h * logo_aspect) / max(aspect, 0.1);
        let min_x = clamp(half_w, 0.05, 0.45);
        let max_x = 1.0 - min_x;
        let min_y = clamp(half_h, 0.05, 0.45);
        let max_y = 1.0 - min_y;
        let px = abs(fract(tt * 0.13 + 0.2) * 2.0 - 1.0);
        let py = abs(fract(tt * 0.17 + 0.5) * 2.0 - 1.0);
        center = vec2<f32>(mix(min_x, max_x, px), mix(min_y, max_y, py));
    }

    // Coordenadas locales relativas al centro del logo (corrigiendo aspecto).
    var p = vec2<f32>((uv.x - center.x) * aspect, uv.y - center.y);

    // 6: Glitch cromatico
    var chroma = 0.0;
    if (anim >= 5.5) {
        let pulse = step(0.72, fract(tt * 0.65));
        let slice = floor(uv.y * 28.0 + floor(tt * 14.0));
        let jitter = (hash(vec2<f32>(slice, floor(tt * 12.0))) - 0.5) * 0.045 * pulse;
        p.x += jitter;
        chroma = 0.016 * (0.35 + 0.65 * pulse);
    }

    let c_r = cos(rot);
    let s_r = sin(rot);
    let rp = vec2<f32>(p.x * c_r - p.y * s_r, p.x * s_r + p.y * c_r);

    let box_h = scale * 0.72;
    let box_w = box_h * logo_aspect;
    let luv = vec2<f32>((rp.x / max(box_w * flip_x, 0.0001)) + 0.5, (rp.y / max(box_h, 0.0001)) + 0.5);

    if (luv.x < 0.0 || luv.x > 1.0 || luv.y < 0.0 || luv.y > 1.0) {
        return vec4<f32>(0.0);
    }

    var sample_col = textureSampleLevel(logo_tex, source_sampler, luv, 0.0);
    if (chroma > 0.0001) {
        let r_s = textureSampleLevel(logo_tex, source_sampler, clamp(luv + vec2<f32>(chroma, 0.0), vec2<f32>(0.0), vec2<f32>(1.0)), 0.0);
        let b_s = textureSampleLevel(logo_tex, source_sampler, clamp(luv - vec2<f32>(chroma, 0.0), vec2<f32>(0.0), vec2<f32>(1.0)), 0.0);
        sample_col = vec4<f32>(r_s.r, sample_col.g, b_s.b, max(sample_col.a, max(r_s.a, b_s.a) * 0.75));
    }

    // Brillo de borde opcional
    let glow_amt = u.extra_b.z;
    if (glow_amt > 0.01) {
        let eps = vec2<f32>(0.018, 0.018);
        let a1 = textureSampleLevel(logo_tex, source_sampler, clamp(luv + vec2<f32>(eps.x, 0.0), vec2<f32>(0.0), vec2<f32>(1.0)), 0.0).a;
        let a2 = textureSampleLevel(logo_tex, source_sampler, clamp(luv - vec2<f32>(eps.x, 0.0), vec2<f32>(0.0), vec2<f32>(1.0)), 0.0).a;
        let a3 = textureSampleLevel(logo_tex, source_sampler, clamp(luv + vec2<f32>(0.0, eps.y), vec2<f32>(0.0), vec2<f32>(1.0)), 0.0).a;
        let a4 = textureSampleLevel(logo_tex, source_sampler, clamp(luv - vec2<f32>(0.0, eps.y), vec2<f32>(0.0), vec2<f32>(1.0)), 0.0).a;
        let halo = clamp((a1 + a2 + a3 + a4) * 0.25 - sample_col.a, 0.0, 1.0);
        let glow_rgb = vec3<f32>(0.75, 0.35, 1.0) * halo * glow_amt * 1.4;
        sample_col = vec4<f32>(sample_col.rgb + glow_rgb, clamp(sample_col.a + halo * glow_amt * 0.65, 0.0, 1.0));
    }

    return vec4<f32>(sample_col.rgb, sample_col.a * u.logo_b.z);
}

fn sample_text_bit(sx: f32, sy: f32, strip_w: f32) -> f32 {
    if (sx < 0.0 || sx >= strip_w || sy < 0.0 || sy >= 7.0) {
        return 0.0;
    }
    return textureLoad(led_tex, vec2<i32>(i32(sx), i32(sy)), 0).r;
}

fn rain_palette_color(kind: f32) -> vec3<f32> {
    if (kind < 0.5) {
        return vec3<f32>(0.15, 1.0, 0.35);
    }
    if (kind < 1.5) {
        return vec3<f32>(0.10, 0.85, 1.0);
    }
    return vec3<f32>(1.0, 0.20, 0.70);
}

/// Lluvia digital: columnas con cabeza blanca y estela que se desvanece.
fn rain_overlay(
    uv: vec2<f32>,
    size: vec2<f32>,
    time: f32,
    intensity: f32,
    speed: f32,
    cell: f32,
    palette: f32,
) -> vec3<f32> {
    let c = max(cell, 4.0);
    let cols = max(floor(size.x / c), 1.0);
    let rows = max(floor(size.y / c), 1.0);
    let col_f = uv.x * cols;
    let row_f = uv.y * rows;
    let col = floor(col_f);
    let row = floor(row_f);
    let h1 = hash(vec2<f32>(col, 1.7));
    let h2 = hash(vec2<f32>(col, 9.2));
    let h3 = hash(vec2<f32>(col, 4.4));
    let col_speed = speed * (0.45 + 0.9 * h1);
    let tail = 5.0 + 18.0 * h3;
    let head = fract(time * col_speed * 0.11 + h2) * (rows + tail);
    let dist = head - row_f;
    var alpha = 0.0;
    if (dist >= -0.5 && dist < tail) {
        alpha = pow(clamp(1.0 - max(dist, 0.0) / tail, 0.0, 1.0), 1.8);
    }
    let is_head = 1.0 - smoothstep(0.0, 1.2, abs(dist + 0.2));
    let glyph_hash = hash(vec2<f32>(
        col * 3.7 + floor(time * (4.0 + 6.0 * h1)) * 0.77,
        row,
    ));
    let flicker = step(0.16, glyph_hash);
    let local = vec2<f32>(fract(col_f), fract(row_f));
    let shape = step(0.16, local.x)
        * step(local.x, 0.84)
        * step(0.16, local.y)
        * step(local.y, 0.84);
    let base = rain_palette_color(palette);
    let glow = base * alpha * (0.55 + 0.45 * glyph_hash) * flicker * shape;
    let head_col = vec3<f32>(0.95, 1.0, 0.95) * is_head * flicker * shape;
    return (glow * 1.25 + head_col * 0.8) * intensity;
}

@fragment
fn fs_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let size = u.canvas.xy;
    let raw_uv = position.xy / size;
    let time = u.canvas.z;
    let aspect = size.x / size.y;

    // Caleidoscopio opcional para el fondo y los efectos base.
    var uv = apply_kaleidoscope(raw_uv, aspect, u.image.w, time);

    // Refraccion de agua sobre el fondo/pixel art si el sistema de agua esta activo.
    let water_intensity = u.water.x;
    let water_speed = max(u.water.y, 0.05);
    let water_scale = max(u.water.z, 0.2);
    let water_refract = u.water.w;
    let water_level = clamp(u.water_b.y, 0.15, 1.0);
    let water_top = 1.0 - water_level;
    var water_mask = 0.0;
    var scene_uv = uv;
    if (water_intensity > 0.001) {
        let wave_line = water_top + sin(uv.x * aspect * 4.5 * water_scale + time * water_speed * 2.2) * 0.018 * (1.0 - step(0.98, water_level));
        water_mask = smoothstep(wave_line - 0.015, wave_line + 0.03, uv.y);
        if (water_level >= 0.98) {
            water_mask = 1.0;
        }
        let wt = time * water_speed;
        let rx = sin(uv.y * 14.0 * water_scale + wt * 2.4 + cos(uv.x * 10.0 * water_scale - wt)) * 0.012;
        let ry = cos(uv.x * 12.0 * water_scale - wt * 2.1 + sin(uv.y * 9.0 * water_scale + wt)) * 0.012;
        scene_uv = clamp(uv + vec2<f32>(rx, ry) * water_refract * water_intensity * water_mask, vec2<f32>(0.0), vec2<f32>(1.0));
    }

    // Base pixel art: cada celda muestrea el centro de un bloque de `pixel_size` px.
    let pixel_size = max(u.pixel.x, 1.0);
    let cells = size / pixel_size;
    let cell_index = floor(scene_uv * cells);
    let cell_uv = (cell_index + 0.5) / cells;

    var color = backdrop(cell_uv, aspect, time);
    if (u.canvas.w > 0.5) {
        let image_aspect = max(u.image.z, 0.001);
        var iuv = cell_uv;
        if (aspect > image_aspect) {
            iuv = vec2<f32>(cell_uv.x, (cell_uv.y - 0.5) * (image_aspect / aspect) + 0.5);
        } else {
            iuv = vec2<f32>((cell_uv.x - 0.5) * (aspect / image_aspect) + 0.5, cell_uv.y);
        }
        var c = textureSampleLevel(source_tex, source_sampler, iuv, 0.0).rgb;
        let levels = max(u.pixel.y, 2.0);
        let threshold = (bayer4(vec2<i32>(cell_index)) - 0.5) * u.pixel.z / levels;
        c = clamp(floor(c * levels + threshold + 0.5) / levels, vec3<f32>(0.0), vec3<f32>(1.0));
        if (u.pixel.w > 0.001) {
            var hsv = rgb2hsv(c);
            hsv.x = fract(hsv.x + time * u.pixel.w * 0.18);
            c = hsv2rgb(hsv);
        }
        color = c;
    }

    // FX Extra: Aurora / Ondas de plasma.
    if (u.extra_a.x > 0.001) {
        let aurora = aurora_overlay(uv, aspect, time, u.extra_a.x, u.extra_a.y, u.extra_a.z);
        color += aurora;
    }

    // FX Extra: Tunel estelar / Warp.
    if (u.extra_a.w > 0.001) {
        let stars = stars_overlay(uv, aspect, time, u.extra_a.w, u.extra_b.x, u.extra_b.y);
        color += stars;
    }

    // Sistema de agua: tinte acuatico + causticas brillantes + espuma en superficie.
    if (water_intensity > 0.001 && water_mask > 0.001) {
        let wp = vec2<f32>(uv.x * aspect, uv.y) * 2.4 * water_scale;
        let caust = water_caustics(wp, time * water_speed);
        let wcol = water_palette_color(u.water_b.x);
        color = mix(color, color * 0.55 + wcol * 0.45, water_intensity * water_mask * 0.55);
        color += mix(wcol, vec3<f32>(0.90, 0.98, 1.0), 0.55) * caust * water_intensity * water_mask * 0.52;
        if (water_level < 0.98) {
            let crest = exp(-abs(uv.y - (water_top + sin(uv.x * aspect * 4.5 * water_scale + time * water_speed * 2.2) * 0.018)) * 95.0);
            color += vec3<f32>(0.85, 0.97, 1.0) * crest * water_intensity * 0.85;
        }
    }

    // Fuego procedural aditivo + chispas desde el borde inferior.
    let fire_intensity = u.fire.x;
    if (fire_intensity > 0.001) {
        color += fire_overlay(uv, aspect, time, fire_intensity, u.fire.y, u.fire.z, u.fire.w);
    }

    // Fluido (humo de colores): colorante advectado con sombreado por gradiente.
    let dye_texel = 1.0 / vec2<f32>(textureDimensions(dye_tex, 0));
    let dye_c = textureSampleLevel(dye_tex, dye_sampler, uv, 0.0).rgb;
    let lc = textureSampleLevel(dye_tex, dye_sampler, uv - vec2<f32>(dye_texel.x, 0.0), 0.0).rgb;
    let rc = textureSampleLevel(dye_tex, dye_sampler, uv + vec2<f32>(dye_texel.x, 0.0), 0.0).rgb;
    let tc = textureSampleLevel(dye_tex, dye_sampler, uv + vec2<f32>(0.0, dye_texel.y), 0.0).rgb;
    let bc = textureSampleLevel(dye_tex, dye_sampler, uv - vec2<f32>(0.0, dye_texel.y), 0.0).rgb;
    let gx = length(rc) - length(lc);
    let gy = length(tc) - length(bc);
    let normal = normalize(vec3<f32>(gx, gy, length(dye_texel)));
    let diffuse = clamp(dot(normal, vec3<f32>(0.0, 0.0, 1.0)) + 0.7, 0.7, 1.0);
    let dye = clamp(dye_c * diffuse, vec3<f32>(0.0), vec3<f32>(1.0));
    let base_clamped = clamp(color, vec3<f32>(0.0), vec3<f32>(1.0));
    let screened = 1.0 - (1.0 - base_clamped) * (1.0 - dye);
    let dye_peak = max(dye.r, max(dye.g, dye.b));
    let dye_alpha = clamp(dye_peak * 1.2, 0.0, 0.95) * 0.6;
    color = mix(screened, dye, dye_alpha);

    // Sistema de burbujas iridiscentes.
    if (u.bubbles.x > 0.001) {
        let bub = bubbles_overlay(
            raw_uv,
            aspect,
            time,
            u.bubbles.x,
            u.bubbles.y,
            u.bubbles.z,
            u.bubbles.w,
            u.bubbles_b.x,
        );
        let bc_clamped = clamp(color, vec3<f32>(0.0), vec3<f32>(1.0));
        color = 1.0 - (1.0 - bc_clamped) * (1.0 - clamp(bub, vec3<f32>(0.0), vec3<f32>(1.0)));
    }

    // Logo animado (encima de los efectos de fondo, con transparencia alfa).
    if (u.logo_a.x > 0.5) {
        let logo = sample_animated_logo(raw_uv, aspect, time);
        if (logo.a > 0.001) {
            color = mix(color, logo.rgb, clamp(logo.a, 0.0, 1.0));
        }
    }

    // Generador de textos: Cartel LED, Neon, Titulo, Onda y Glitch.
    if (u.led_a.x > 0.5) {
        let style = u.led_a.w;
        let anim_mode = u.led_c.z;
        let glow_strength = max(u.led_c.w, 0.0);
        let strip_w = max(u.led_b.w, 1.0);

        var led_size = max(u.led_a.z, 2.0);
        // Animacion 2: Pulso de escala
        if (anim_mode > 1.5 && anim_mode < 2.5) {
            led_size *= 1.0 + 0.14 * sin(time * 4.0);
        }

        let band_h = 7.0 * led_size;
        let center_y = clamp(u.led_c.x, 0.08, 0.92) * size.y;
        let y_top = center_y - band_h * 0.5;
        let px = position.x;
        let py = position.y;
        let margin_px = max(led_size * 1.4, 8.0);
        let in_band = smoothstep(y_top - margin_px, y_top, py)
            * (1.0 - smoothstep(y_top + band_h, y_top + band_h + margin_px, py));

        if (in_band > 0.001) {
            let bg_opacity = clamp(u.led_c.y, 0.0, 1.0);
            if (bg_opacity > 0.001) {
                color *= 1.0 - bg_opacity * in_band;
            }
            // Desplazamiento horizontal segun modo de animacion
            var col_f = 0.0;
            let text_w_px = strip_w * led_size;
            if (anim_mode < 0.5) {
                // 0: Marquesina deslizante en bucle
                let scroll_px = u.led_a.y * led_size;
                col_f = (px + scroll_px) / led_size;
            } else if (anim_mode < 3.5) {
                // 1: Fijo centrado, 2: Pulso centrado, 3: Onda centrada
                let x_left = (size.x - text_w_px) * 0.5;
                col_f = (px - x_left) / led_size;
            } else {
                // 4: Rebote horizontal
                let travel = max(abs(size.x - text_w_px) * 0.5, led_size * 4.0);
                let x_left = (size.x - text_w_px) * 0.5 + sin(time * 1.4) * travel;
                col_f = (px - x_left) / led_size;
            }

            // Onda vertical (si estilo Onda o animacion Onda)
            var y_wave = 0.0;
            if (style > 2.5 && style < 3.5 || (anim_mode > 2.5 && anim_mode < 3.5)) {
                y_wave = sin(col_f * 0.45 + time * 4.2) * led_size * 0.75;
            }
            // Jitter horizontal en estilo Glitch
            var x_glitch = 0.0;
            if (style >= 3.5) {
                let row_band = floor((py - y_top) / max(led_size * 0.5, 2.0));
                let g_pulse = step(0.68, fract(time * 1.3));
                x_glitch = (hash(vec2<f32>(row_band, floor(time * 16.0))) - 0.5) * 1.8 * g_pulse;
            }

            let adj_col_f = col_f + x_glitch;
            let row_f = (py - y_top + y_wave) / led_size;
            let cell_x = floor(adj_col_f);
            let cell_y = floor(row_f);
            var sx = cell_x;
            if (anim_mode < 0.5) {
                sx = ((cell_x % strip_w) + strip_w) % strip_w;
            }
            let lit = sample_text_bit(sx, cell_y, strip_w) > 0.5;
            let local = vec2<f32>(fract(adj_col_f), fract(row_f)) - vec2<f32>(0.5);
            let led_color = u.led_b.rgb;
            let bc = clamp(color, vec3<f32>(0.0), vec3<f32>(1.0));

            if (style < 0.5) {
                // Estilo 0: Cartel LED clasico (puntos redondos + matriz)
                if (py >= y_top && py < y_top + band_h) {
                    let dist = length(local) * 2.0;
                    let led_dot = 1.0 - smoothstep(0.55, 0.80, dist);
                    let led_glow = exp(-dist * dist * 3.0) * 0.35 * glow_strength;
                    if (lit) {
                        let lit_color = clamp(led_color * (led_dot * 1.35 + led_glow), vec3<f32>(0.0), vec3<f32>(1.0));
                        color = 1.0 - (1.0 - bc) * (1.0 - lit_color);
                        color += led_color * led_dot * 0.25 + vec3<f32>(0.25) * led_dot * led_dot;
                    } else {
                        color += led_color * led_dot * 0.05;
                    }
                }
            } else if (style < 1.5) {
                // Estilo 1: Neon brillante con halo suave en celdas vecinas
                var neighbor = 0.0;
                neighbor += sample_text_bit(sx - 1.0, cell_y, strip_w);
                neighbor += sample_text_bit(sx + 1.0, cell_y, strip_w);
                neighbor += sample_text_bit(sx, cell_y - 1.0, strip_w);
                neighbor += sample_text_bit(sx, cell_y + 1.0, strip_w);
                let halo = clamp(neighbor * 0.22 * glow_strength, 0.0, 0.85);
                if (lit) {
                    let core = 1.0 - smoothstep(0.32, 0.56, max(abs(local.x), abs(local.y)));
                    color = mix(color, led_color * 1.2 + vec3<f32>(0.45) * core, 0.92);
                } else if (halo > 0.01) {
                    color += led_color * halo * 0.65;
                }
            } else if (style < 2.5 || style < 3.5) {
                // Estilo 2: Titulo limpio con sombra / Estilo 3: Onda
                let shadow = sample_text_bit(sx - 0.35, cell_y - 0.35, strip_w) > 0.5;
                if (shadow && !lit) {
                    color *= 0.35;
                }
                if (lit) {
                    let bevel = 0.85 + 0.25 * (0.5 - local.y);
                    color = mix(color, led_color * bevel, 0.95);
                }
            } else {
                // Estilo 4: Glitch RGB (separacion cromatica)
                let lit_r = sample_text_bit(sx + 0.55, cell_y, strip_w) > 0.5;
                let lit_b = sample_text_bit(sx - 0.55, cell_y, strip_w) > 0.5;
                var glitch_col = vec3<f32>(0.0);
                if (lit_r) {
                    glitch_col.r += 1.0;
                }
                if (lit) {
                    glitch_col += led_color;
                }
                if (lit_b) {
                    glitch_col.b += 1.0;
                }
                if (length(glitch_col) > 0.01) {
                    color = 1.0 - (1.0 - bc) * (1.0 - clamp(glitch_col, vec3<f32>(0.0), vec3<f32>(1.0)));
                }
            }
        }
    }

    // Lluvia digital estilo Matrix: columnas de glifos con cabeza brillante.
    let rain_intensity = u.rain.x;
    if (rain_intensity > 0.001) {
        let rain = rain_overlay(
            raw_uv,
            size,
            time,
            rain_intensity,
            u.rain.y,
            u.rain.z,
            u.rain.w,
        );
        let bc_rain = clamp(color, vec3<f32>(0.0), vec3<f32>(1.0));
        color = 1.0 - (1.0 - bc_rain) * (1.0 - clamp(rain, vec3<f32>(0.0), vec3<f32>(1.0)));
    }

    // Vineta muy suave.
    let vig = smoothstep(0.25, 1.05, length(raw_uv - vec2<f32>(0.5, 0.5)));
    color *= 1.0 - 0.12 * vig;
    return vec4<f32>(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
