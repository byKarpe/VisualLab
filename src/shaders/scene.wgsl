// Escena compuesta: pixel art de la imagen + fuego procedural + fluido (humo)
// con sombreado tipo WebGL-Fluid-Simulation + cartel LED + lluvia digital.

struct Params {
    // ancho, alto, tiempo (s), 1 si hay imagen
    canvas: vec4<f32>,
    // tamano de pixel en px de salida, niveles de color, trama (0/1), ciclo de color
    pixel: vec4<f32>,
    // intensidad del fuego, velocidad, paleta (0 clasico, 1 verde, 2 azul), reservado
    fire: vec4<f32>,
    // ancho y alto de la imagen fuente, aspecto de la imagen, reservado
    image: vec4<f32>,
    // cartel LED: activo (0/1), desplazamiento en celdas, tamano de LED en px, reservado
    led_a: vec4<f32>,
    // cartel LED: color rgb, ancho de la tira en celdas
    led_b: vec4<f32>,
    // lluvia digital: intensidad, velocidad, tamano de celda en px, paleta (0 verde, 1 cian, 2 magenta)
    rain: vec4<f32>,
};

@group(0) @binding(0) var source_tex: texture_2d<f32>;
@group(0) @binding(1) var source_sampler: sampler;
@group(0) @binding(2) var dye_tex: texture_2d<f32>;
@group(0) @binding(3) var dye_sampler: sampler;
@group(0) @binding(4) var<uniform> u: Params;
@group(0) @binding(5) var led_tex: texture_2d<f32>;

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

/// Fondo continuo del estandar Mac Seamless (#160B2E -> #2B1456 + halos).
fn backdrop(uv: vec2<f32>, aspect: f32, time: f32) -> vec3<f32> {
    let top = vec3<f32>(0.086, 0.043, 0.180);
    let bottom = vec3<f32>(0.169, 0.078, 0.337);
    var c = mix(top, bottom, smoothstep(0.0, 1.0, uv.y));
    let p1 = vec2<f32>((uv.x - 0.62) * aspect, uv.y - 0.42);
    c += vec3<f32>(0.42, 0.11, 0.60) * 0.22 * (1.0 - smoothstep(0.0, 0.55, length(p1)));
    let p2 = vec2<f32>((uv.x - 0.22) * aspect, uv.y - 0.72);
    c += vec3<f32>(0.66, 0.14, 0.60) * 0.16 * (1.0 - smoothstep(0.0, 0.50, length(p2)));
    c *= 0.98 + 0.02 * sin(time * 0.5);
    return c;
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
    let a = mix(vec3<f32>(0.0, 0.0, 0.05), vec3<f32>(0.05, 0.12, 0.65), smoothstep(0.0, 0.35, t));
    let b = mix(a, vec3<f32>(0.10, 0.50, 1.0), smoothstep(0.3, 0.7, t));
    let c = mix(b, vec3<f32>(0.55, 0.85, 1.0), smoothstep(0.65, 0.9, t));
    return mix(c, vec3<f32>(0.95, 0.98, 1.0), smoothstep(0.9, 1.0, t));
}

fn fire_overlay(uv: vec2<f32>, aspect: f32, time: f32, intensity: f32, speed: f32, kind: f32) -> vec3<f32> {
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
    return fire_palette(clamp(heat * 1.15, 0.0, 1.0), kind) * shape * (0.45 + 0.40 * intensity);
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
    let uv = position.xy / size;
    let time = u.canvas.z;
    let aspect = size.x / size.y;

    // Base pixel art: cada celda muestrea el centro de un bloque de `pixel_size` px.
    let pixel_size = max(u.pixel.x, 1.0);
    let cells = size / pixel_size;
    let cell_index = floor(uv * cells);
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
        var c = textureSample(source_tex, source_sampler, iuv).rgb;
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

    // Fuego procedural aditivo desde el borde inferior.
    let fire_intensity = u.fire.x;
    if (fire_intensity > 0.001) {
        color += fire_overlay(uv, aspect, time, fire_intensity, u.fire.y, u.fire.z);
    }

    // Fluido (humo y haces de luz): colorante advectado con sombreado por
    // gradiente de luminancia, igual que la vista de WebGL-Fluid-Simulation.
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
    // Mezcla por pantalla (brillo) con cuerpo de color saturado encima:
    // sobre fondo negro queda el colorante original y sobre pixel art brillante
    // conserva la saturacion del fluido.
    let base_clamped = clamp(color, vec3<f32>(0.0), vec3<f32>(1.0));
    let screened = 1.0 - (1.0 - base_clamped) * (1.0 - dye);
    let dye_peak = max(dye.r, max(dye.g, dye.b));
    let dye_alpha = clamp(dye_peak * 1.2, 0.0, 0.95) * 0.6;
    color = mix(screened, dye, dye_alpha);

    // Cartel LED: tira de texto 5x7 en una banda central con LEDs redondos.
    if (u.led_a.x > 0.5) {
        let led_size = max(u.led_a.z, 2.0);
        let band_h = 7.0 * led_size;
        let y_top = (size.y - band_h) * 0.5;
        let px = position.x;
        let py = position.y;
        let in_band = smoothstep(y_top - 6.0, y_top, py)
            * (1.0 - smoothstep(y_top + band_h, y_top + band_h + 6.0, py));
        if (in_band > 0.001) {
            // Panel oscuro detras de los LEDs para que brillen como cartel.
            color *= 1.0 - 0.55 * in_band;
            if (py >= y_top && py < y_top + band_h) {
                let scroll_px = u.led_a.y * led_size;
                let col_f = (px + scroll_px) / led_size;
                let row_f = (py - y_top) / led_size;
                let cell_x = floor(col_f);
                let cell_y = floor(row_f);
                let strip_w = max(u.led_b.w, 1.0);
                let sx = ((cell_x % strip_w) + strip_w) % strip_w;
                var lit = false;
                if (sx >= 0.0 && sx < strip_w && cell_y >= 0.0 && cell_y < 7.0) {
                    let bit = textureLoad(
                        led_tex,
                        vec2<i32>(i32(sx), i32(cell_y)),
                        0,
                    ).r;
                    lit = bit > 0.5;
                }
                let local = vec2<f32>(fract(col_f), fract(row_f)) - vec2<f32>(0.5);
                let dist = length(local) * 2.0;
                let led_dot = 1.0 - smoothstep(0.55, 0.80, dist);
                let led_glow = exp(-dist * dist * 3.0) * 0.35;
                let led_color = u.led_b.rgb;
                let base_clamped = clamp(color, vec3<f32>(0.0), vec3<f32>(1.0));
                if (lit) {
                    let lit_color = clamp(
                        led_color * (led_dot * 1.35 + led_glow),
                        vec3<f32>(0.0),
                        vec3<f32>(1.0),
                    );
                    color = 1.0 - (1.0 - base_clamped) * (1.0 - lit_color);
                    color += led_color * led_dot * 0.25 + vec3<f32>(0.25) * led_dot * led_dot;
                } else {
                    // LEDs apagados tenues: se ve la matriz del cartel.
                    color += led_color * led_dot * 0.05;
                }
            }
        }
    }

    // Lluvia digital estilo Matrix: columnas de glifos con cabeza brillante.
    let rain_intensity = u.rain.x;
    if (rain_intensity > 0.001) {
        let rain = rain_overlay(
            uv,
            size,
            time,
            rain_intensity,
            u.rain.y,
            u.rain.z,
            u.rain.w,
        );
        let base_clamped = clamp(color, vec3<f32>(0.0), vec3<f32>(1.0));
        color = 1.0 - (1.0 - base_clamped) * (1.0 - clamp(rain, vec3<f32>(0.0), vec3<f32>(1.0)));
    }

    // Vineta muy suave.
    let vig = smoothstep(0.25, 1.05, length(uv - vec2<f32>(0.5, 0.5)));
    color *= 1.0 - 0.12 * vig;
    return vec4<f32>(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
