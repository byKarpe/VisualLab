// Simulacion de fluidos 2D al estilo WebGL-Fluid-Simulation (Pavel Dobryakov):
// curl, vorticidad, divergencia, presion Jacobi, gradiente, adveccion y splats.

struct Params {
    // texelX, texelY, dt, disipacion
    a: vec4<f32>,
    // puntoX, puntoY, aspecto, radio
    b: vec4<f32>,
    // colorR, colorG, colorB, fuerzaCurl (o presion en clear)
    c: vec4<f32>,
};

@group(0) @binding(0) var tex0: texture_2d<f32>;
@group(0) @binding(1) var tex_sampler: sampler;
@group(0) @binding(2) var tex1: texture_2d<f32>;
@group(0) @binding(3) var<uniform> p: Params;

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

fn uv_at(position: vec4<f32>) -> vec2<f32> {
    return position.xy * p.a.xy;
}

@fragment
fn curl_fs(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = uv_at(position);
    let dx = vec2<f32>(p.a.x, 0.0);
    let dy = vec2<f32>(0.0, p.a.y);
    let l = textureSampleLevel(tex0, tex_sampler, uv - dx, 0.0).y;
    let r = textureSampleLevel(tex0, tex_sampler, uv + dx, 0.0).y;
    let t = textureSampleLevel(tex0, tex_sampler, uv + dy, 0.0).x;
    let b = textureSampleLevel(tex0, tex_sampler, uv - dy, 0.0).x;
    let vorticity = (r - l) - (t - b);
    return vec4<f32>(0.5 * vorticity, 0.0, 0.0, 1.0);
}

@fragment
fn vorticity_fs(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = uv_at(position);
    let dx = vec2<f32>(p.a.x, 0.0);
    let dy = vec2<f32>(0.0, p.a.y);
    let l = textureSampleLevel(tex0, tex_sampler, uv - dx, 0.0).y;
    let r = textureSampleLevel(tex0, tex_sampler, uv + dx, 0.0).y;
    let t = textureSampleLevel(tex0, tex_sampler, uv + dy, 0.0).x;
    let b = textureSampleLevel(tex0, tex_sampler, uv - dy, 0.0).x;
    let c = textureSampleLevel(tex1, tex_sampler, uv, 0.0).x;
    var force = 0.5 * vec2<f32>(abs(t) - abs(b), abs(r) - abs(l));
    force = force / (length(force) + 0.0001);
    force = force * c * p.c.w;
    force.y = -force.y;
    var velocity = textureSampleLevel(tex0, tex_sampler, uv, 0.0).xy;
    velocity = velocity + force * p.a.z;
    velocity = clamp(velocity, vec2<f32>(-1000.0), vec2<f32>(1000.0));
    return vec4<f32>(velocity, 0.0, 1.0);
}

@fragment
fn divergence_fs(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = uv_at(position);
    let dx = vec2<f32>(p.a.x, 0.0);
    let dy = vec2<f32>(0.0, p.a.y);
    let l = textureSampleLevel(tex0, tex_sampler, uv - dx, 0.0).x;
    let r = textureSampleLevel(tex0, tex_sampler, uv + dx, 0.0).x;
    let t = textureSampleLevel(tex0, tex_sampler, uv + dy, 0.0).y;
    let b = textureSampleLevel(tex0, tex_sampler, uv - dy, 0.0).y;
    let divergence = 0.5 * (r - l + t - b);
    return vec4<f32>(divergence, 0.0, 0.0, 1.0);
}

@fragment
fn clear_fs(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = uv_at(position);
    let value = textureSampleLevel(tex0, tex_sampler, uv, 0.0).x * p.a.w;
    return vec4<f32>(value, 0.0, 0.0, 1.0);
}

@fragment
fn pressure_fs(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = uv_at(position);
    let dx = vec2<f32>(p.a.x, 0.0);
    let dy = vec2<f32>(0.0, p.a.y);
    let l = textureSampleLevel(tex0, tex_sampler, uv - dx, 0.0).x;
    let r = textureSampleLevel(tex0, tex_sampler, uv + dx, 0.0).x;
    let t = textureSampleLevel(tex0, tex_sampler, uv + dy, 0.0).x;
    let b = textureSampleLevel(tex0, tex_sampler, uv - dy, 0.0).x;
    let divergence = textureSampleLevel(tex1, tex_sampler, uv, 0.0).x;
    let pressure = (l + r + b + t - divergence) * 0.25;
    return vec4<f32>(pressure, 0.0, 0.0, 1.0);
}

@fragment
fn gradient_fs(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = uv_at(position);
    let dx = vec2<f32>(p.a.x, 0.0);
    let dy = vec2<f32>(0.0, p.a.y);
    let l = textureSampleLevel(tex0, tex_sampler, uv - dx, 0.0).x;
    let r = textureSampleLevel(tex0, tex_sampler, uv + dx, 0.0).x;
    let t = textureSampleLevel(tex0, tex_sampler, uv + dy, 0.0).x;
    let b = textureSampleLevel(tex0, tex_sampler, uv - dy, 0.0).x;
    let velocity = textureSampleLevel(tex1, tex_sampler, uv, 0.0).xy;
    let corrected = velocity - vec2<f32>(r - l, t - b);
    return vec4<f32>(corrected, 0.0, 1.0);
}

@fragment
fn advect_fs(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    // a.xy = texel del destino; b.xy = texel de la rejilla de velocidad.
    let uv = uv_at(position);
    let dt = p.a.z;
    let velocity_texel = vec2<f32>(p.b.x, p.b.y);
    let velocity = textureSampleLevel(tex0, tex_sampler, uv, 0.0).xy;
    let coord = uv - dt * velocity * velocity_texel;
    let source = textureSampleLevel(tex1, tex_sampler, coord, 0.0);
    let decay = 1.0 / (1.0 + p.a.w * dt);
    return vec4<f32>(source.rgb * decay, 1.0);
}

@fragment
fn splat_fs(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = uv_at(position);
    var point = uv - p.b.xy;
    point.x = point.x * p.b.z;
    let splat = exp(-dot(point, point) / max(p.b.w, 0.000001)) * p.c.xyz;
    let base = textureSampleLevel(tex0, tex_sampler, uv, 0.0).xyz;
    return vec4<f32>(base + splat, 1.0);
}
