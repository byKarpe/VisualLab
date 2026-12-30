//! Simulación de fluidos 2D en GPU al estilo WebGL-Fluid-Simulation
//! (Pavel Dobryakov / Puzzlio Studio): advección semi-lagrangiana, confinamiento
//! de vorticidad, proyección de presión Jacobi y colorante advectado.

use crate::pointer::Splat;
use eframe::wgpu;

/// Resolución mínima de la rejilla de velocidad (el otro eje sale del aspecto).
pub const SIM_MIN: u32 = 128;
/// Resolución de la rejilla de velocidad para 16:9 (228 × 128, como el original).
pub const SIM_WIDTH: u32 = 228;
/// Alto de la rejilla de velocidad.
pub const SIM_HEIGHT: u32 = 128;
/// Ancho de la textura de colorante.
pub const DYE_WIDTH: u32 = 1024;
/// Alto de la textura de colorante.
pub const DYE_HEIGHT: u32 = 576;

/// Iteraciones de Jacobi para la presión.
pub const PRESSURE_ITERATIONS: usize = 20;
/// Disipación de la presión (multiplicador por fotograma).
pub const PRESSURE_DISSIPATION: f32 = 0.8;
/// Fuerza del confinamiento de vorticidad.
pub const CURL_STRENGTH: f32 = 30.0;
/// Disipación de la velocidad.
pub const VELOCITY_DISSIPATION: f32 = 0.2;
/// Radio de splat por defecto en unidades del simulador (0.25 como el original).
pub const DEFAULT_SPLAT_RADIUS: f32 = 0.25;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const UNIFORM_BYTES: u64 = 48;

struct FluidTexture {
    // La vista mantiene viva la textura; el campo se guarda por claridad.
    _texture: wgpu::Texture,
    view: wgpu::TextureView,
}

/// Simulación completa: velocidad, colorante, divergencia, curl y presión.
pub struct FluidSim {
    device: wgpu::Device,
    queue: wgpu::Queue,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    pipeline_curl: wgpu::RenderPipeline,
    pipeline_vorticity: wgpu::RenderPipeline,
    pipeline_divergence: wgpu::RenderPipeline,
    pipeline_clear: wgpu::RenderPipeline,
    pipeline_pressure: wgpu::RenderPipeline,
    pipeline_gradient: wgpu::RenderPipeline,
    pipeline_advect: wgpu::RenderPipeline,
    pipeline_splat: wgpu::RenderPipeline,

    velocity: [FluidTexture; 2],
    dye: [FluidTexture; 2],
    divergence: FluidTexture,
    curl: FluidTexture,
    pressure: [FluidTexture; 2],
    dummy: wgpu::TextureView,
    velocity_idx: usize,
    dye_idx: usize,
    pressure_idx: usize,

    buf_curl: wgpu::Buffer,
    buf_vorticity: wgpu::Buffer,
    buf_divergence: wgpu::Buffer,
    buf_clear: wgpu::Buffer,
    buf_pressure: wgpu::Buffer,
    buf_gradient: wgpu::Buffer,
    buf_advect_velocity: wgpu::Buffer,
    buf_advect_dye: wgpu::Buffer,
    buf_splat_velocity: wgpu::Buffer,
    buf_splat_dye: wgpu::Buffer,
}

impl FluidSim {
    /// Crea la simulación (devuelve `None` solo si falla la creación de recursos).
    #[must_use]
    pub fn new(device: wgpu::Device, queue: wgpu::Queue) -> Option<Self> {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("visual-lab-fluid-shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/fluid.wgsl").into()),
        });
        let texture_entry = |binding: u32| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("visual-lab-fluid-layout"),
            entries: &[
                texture_entry(0),
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                texture_entry(2),
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(UNIFORM_BYTES),
                    },
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("visual-lab-fluid-pipeline-layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let make_pipeline = |label: &str, entry: &str| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    buffers: &[],
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(entry),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: FORMAT,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("visual-lab-fluid-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let dummy_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("visual-lab-fluid-dummy"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &dummy_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &[0_u8; 8],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(8),
                rows_per_image: Some(1),
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        let dummy = dummy_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let make_buffer = |label: &str| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: UNIFORM_BYTES,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };

        let mut sim = Self {
            pipeline_curl: make_pipeline("fluid-curl", "curl_fs"),
            pipeline_vorticity: make_pipeline("fluid-vorticity", "vorticity_fs"),
            pipeline_divergence: make_pipeline("fluid-divergence", "divergence_fs"),
            pipeline_clear: make_pipeline("fluid-clear", "clear_fs"),
            pipeline_pressure: make_pipeline("fluid-pressure", "pressure_fs"),
            pipeline_gradient: make_pipeline("fluid-gradient", "gradient_fs"),
            pipeline_advect: make_pipeline("fluid-advect", "advect_fs"),
            pipeline_splat: make_pipeline("fluid-splat", "splat_fs"),
            velocity: [
                create_texture(&device, SIM_WIDTH, SIM_HEIGHT, "fluid-velocity-a"),
                create_texture(&device, SIM_WIDTH, SIM_HEIGHT, "fluid-velocity-b"),
            ],
            dye: [
                create_texture(&device, DYE_WIDTH, DYE_HEIGHT, "fluid-dye-a"),
                create_texture(&device, DYE_WIDTH, DYE_HEIGHT, "fluid-dye-b"),
            ],
            divergence: create_texture(&device, SIM_WIDTH, SIM_HEIGHT, "fluid-divergence"),
            curl: create_texture(&device, SIM_WIDTH, SIM_HEIGHT, "fluid-curl-tex"),
            pressure: [
                create_texture(&device, SIM_WIDTH, SIM_HEIGHT, "fluid-pressure-a"),
                create_texture(&device, SIM_WIDTH, SIM_HEIGHT, "fluid-pressure-b"),
            ],
            dummy,
            velocity_idx: 0,
            dye_idx: 0,
            pressure_idx: 0,
            buf_curl: make_buffer("fluid-buf-curl"),
            buf_vorticity: make_buffer("fluid-buf-vorticity"),
            buf_divergence: make_buffer("fluid-buf-divergence"),
            buf_clear: make_buffer("fluid-buf-clear"),
            buf_pressure: make_buffer("fluid-buf-pressure"),
            buf_gradient: make_buffer("fluid-buf-gradient"),
            buf_advect_velocity: make_buffer("fluid-buf-advect-velocity"),
            buf_advect_dye: make_buffer("fluid-buf-advect-dye"),
            buf_splat_velocity: make_buffer("fluid-buf-splat-velocity"),
            buf_splat_dye: make_buffer("fluid-buf-splat-dye"),
            layout,
            sampler,
            device,
            queue,
        };
        sim.clear();
        Some(sim)
    }

    /// Textura actual de colorante (para componerla en la escena).
    #[must_use]
    pub fn dye_view(&self) -> &wgpu::TextureView {
        &self.dye[self.dye_idx].view
    }

    /// Borra velocidad, colorante, presión y campos auxiliares.
    pub fn clear(&mut self) {
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("fluid-clear-encoder"),
            });
        for view in [
            &self.velocity[0].view,
            &self.velocity[1].view,
            &self.dye[0].view,
            &self.dye[1].view,
            &self.divergence.view,
            &self.curl.view,
            &self.pressure[0].view,
            &self.pressure[1].view,
        ] {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("fluid-clear-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }
        self.queue.submit([encoder.finish()]);
        self.velocity_idx = 0;
        self.dye_idx = 0;
        self.pressure_idx = 0;
    }

    /// Inyecta los splats del puntero (velocidad + colorante).
    ///
    /// `radius` va en las mismas unidades que `SPLAT_RADIUS` del original
    /// (0.25 por defecto): se divide entre 100 y se corrige por aspecto.
    pub fn splat(&mut self, splats: &[Splat], radius: f32) {
        let aspect = SIM_WIDTH as f32 / SIM_HEIGHT as f32;
        let mut corrected = radius / 100.0;
        if aspect > 1.0 {
            corrected *= aspect;
        }
        let sim_texel = [1.0 / SIM_WIDTH as f32, 1.0 / SIM_HEIGHT as f32];
        let dye_texel = [1.0 / DYE_WIDTH as f32, 1.0 / DYE_HEIGHT as f32];
        for splat in splats {
            write_uniform(
                &self.queue,
                &self.buf_splat_velocity,
                [
                    sim_texel[0],
                    sim_texel[1],
                    0.0,
                    0.0,
                    splat.u,
                    splat.v,
                    aspect,
                    corrected,
                    splat.dx,
                    splat.dy,
                    0.0,
                    0.0,
                ],
            );
            write_uniform(
                &self.queue,
                &self.buf_splat_dye,
                [
                    dye_texel[0],
                    dye_texel[1],
                    0.0,
                    0.0,
                    splat.u,
                    splat.v,
                    aspect,
                    corrected,
                    splat.color[0],
                    splat.color[1],
                    splat.color[2],
                    0.0,
                ],
            );
            let velocity_next = 1 - self.velocity_idx;
            let dye_next = 1 - self.dye_idx;
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("fluid-splat-encoder"),
                });
            self.pass(
                &mut encoder,
                &self.pipeline_splat,
                &self.velocity[self.velocity_idx].view,
                &self.dummy,
                &self.buf_splat_velocity,
                &self.velocity[velocity_next].view,
            );
            self.pass(
                &mut encoder,
                &self.pipeline_splat,
                &self.dye[self.dye_idx].view,
                &self.dummy,
                &self.buf_splat_dye,
                &self.dye[dye_next].view,
            );
            self.queue.submit([encoder.finish()]);
            self.velocity_idx = velocity_next;
            self.dye_idx = dye_next;
        }
    }

    /// Avanza la simulación un fotograma (`dt` en segundos).
    ///
    /// `dye_dissipation` controla cuánto se desvanece el humo: la vida media
    /// aproximada es `ln(2) / dye_dissipation` segundos.
    /// `curl_strength` controla la vorticidad (remolinos) del fluido.
    pub fn step(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        dt: f32,
        dye_dissipation: f32,
        curl_strength: f32,
    ) {
        let sx = 1.0 / SIM_WIDTH as f32;
        let sy = 1.0 / SIM_HEIGHT as f32;

        // 1. Curl.
        write_uniform(
            &self.queue,
            &self.buf_curl,
            [sx, sy, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        );
        let vel = self.velocity_idx;
        self.pass(
            encoder,
            &self.pipeline_curl,
            &self.velocity[vel].view,
            &self.dummy,
            &self.buf_curl,
            &self.curl.view,
        );

        // 2. Confinamiento de vorticidad.
        write_uniform(
            &self.queue,
            &self.buf_vorticity,
            [
                sx,
                sy,
                dt,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
                curl_strength.clamp(0.0, 80.0),
            ],
        );
        self.pass(
            encoder,
            &self.pipeline_vorticity,
            &self.velocity[vel].view,
            &self.curl.view,
            &self.buf_vorticity,
            &self.velocity[1 - vel].view,
        );
        self.velocity_idx = 1 - vel;

        // 3. Divergencia.
        write_uniform(
            &self.queue,
            &self.buf_divergence,
            [sx, sy, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        );
        let vel = self.velocity_idx;
        self.pass(
            encoder,
            &self.pipeline_divergence,
            &self.velocity[vel].view,
            &self.dummy,
            &self.buf_divergence,
            &self.divergence.view,
        );

        // 4. Presión: disipar la anterior.
        write_uniform(
            &self.queue,
            &self.buf_clear,
            [
                sx,
                sy,
                0.0,
                PRESSURE_DISSIPATION,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        );
        let p = self.pressure_idx;
        self.pass(
            encoder,
            &self.pipeline_clear,
            &self.pressure[p].view,
            &self.dummy,
            &self.buf_clear,
            &self.pressure[1 - p].view,
        );
        self.pressure_idx = 1 - p;

        // 5. Presión: iteraciones de Jacobi.
        write_uniform(
            &self.queue,
            &self.buf_pressure,
            [sx, sy, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        );
        for _ in 0..PRESSURE_ITERATIONS {
            let p = self.pressure_idx;
            self.pass(
                encoder,
                &self.pipeline_pressure,
                &self.pressure[p].view,
                &self.divergence.view,
                &self.buf_pressure,
                &self.pressure[1 - p].view,
            );
            self.pressure_idx = 1 - p;
        }

        // 6. Restar gradiente de presión a la velocidad.
        write_uniform(
            &self.queue,
            &self.buf_gradient,
            [sx, sy, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        );
        let p = self.pressure_idx;
        let vel = self.velocity_idx;
        self.pass(
            encoder,
            &self.pipeline_gradient,
            &self.pressure[p].view,
            &self.velocity[vel].view,
            &self.buf_gradient,
            &self.velocity[1 - vel].view,
        );
        self.velocity_idx = 1 - vel;

        // 7. Advectar velocidad (destino y velocidad comparten rejilla).
        write_uniform(
            &self.queue,
            &self.buf_advect_velocity,
            [
                sx,
                sy,
                dt,
                VELOCITY_DISSIPATION,
                sx,
                sy,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        );
        let vel = self.velocity_idx;
        self.pass(
            encoder,
            &self.pipeline_advect,
            &self.velocity[vel].view,
            &self.velocity[vel].view,
            &self.buf_advect_velocity,
            &self.velocity[1 - vel].view,
        );
        self.velocity_idx = 1 - vel;

        // 8. Advectar colorante usando la velocidad ya advectada.
        // Destino: rejilla del colorante; desplazamiento: texel de velocidad.
        write_uniform(
            &self.queue,
            &self.buf_advect_dye,
            [
                1.0 / DYE_WIDTH as f32,
                1.0 / DYE_HEIGHT as f32,
                dt,
                dye_dissipation,
                sx,
                sy,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        );
        let vel = self.velocity_idx;
        let dye = self.dye_idx;
        self.pass(
            encoder,
            &self.pipeline_advect,
            &self.velocity[vel].view,
            &self.dye[dye].view,
            &self.buf_advect_dye,
            &self.dye[1 - dye].view,
        );
        self.dye_idx = 1 - dye;
    }

    /// Ejecuta un pase de pantalla completa con su bind group.
    fn pass(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        pipeline: &wgpu::RenderPipeline,
        tex0: &wgpu::TextureView,
        tex1: &wgpu::TextureView,
        uniform: &wgpu::Buffer,
        target: &wgpu::TextureView,
    ) {
        let bind = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("fluid-bind"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(tex0),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(tex1),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: uniform.as_entire_binding(),
                },
            ],
        });
        let mut render = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("fluid-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        render.set_pipeline(pipeline);
        render.set_bind_group(0, &bind, &[]);
        render.draw(0..3, 0..1);
    }
}

fn create_texture(device: &wgpu::Device, width: u32, height: u32, label: &str) -> FluidTexture {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    FluidTexture {
        _texture: texture,
        view,
    }
}

impl FluidSim {
    /// Diagnóstico: media y máximo del canal más alto del colorante actual.
    #[must_use]
    pub fn debug_dye_stats(&self) -> Option<(f32, f32)> {
        use std::sync::mpsc;
        let w = DYE_WIDTH;
        let h = DYE_HEIGHT;
        let row_bytes = (w * 8) as usize;
        let padded = row_bytes.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as usize)
            * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as usize;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("fluid-debug-readback"),
            size: (padded * h as usize) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("fluid-debug-encoder"),
            });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &self.dye[self.dye_idx]._texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded as u32),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit([encoder.finish()]);
        let (sender, receiver) = mpsc::channel();
        buffer.map_async(wgpu::MapMode::Read, .., move |result| {
            let _ = sender.send(result);
        });
        self.device.poll(wgpu::PollType::wait_indefinitely()).ok()?;
        receiver.recv().ok()?.ok()?;
        let mut sum = 0.0_f64;
        let mut max_value = 0.0_f32;
        {
            let mapped = buffer.slice(..).get_mapped_range().ok()?;
            for row in 0..h as usize {
                let start = row * padded;
                for col in 0..w as usize {
                    let base = start + col * 8;
                    let mut pixel_max = 0.0_f32;
                    for channel in 0..3 {
                        let h16 = u16::from_le_bytes([
                            mapped[base + channel * 2],
                            mapped[base + channel * 2 + 1],
                        ]);
                        pixel_max = pixel_max.max(half_to_f32(h16));
                    }
                    sum += f64::from(pixel_max);
                    max_value = max_value.max(pixel_max);
                }
            }
        }
        buffer.unmap();
        Some(((sum / f64::from(w * h)) as f32, max_value))
    }
}

fn half_to_f32(h: u16) -> f32 {
    let sign = u32::from((h >> 15) & 1);
    let exp = u32::from((h >> 10) & 0x1f);
    let frac = u32::from(h & 0x3ff);
    let bits = if exp == 0 {
        if frac == 0 {
            sign << 31
        } else {
            let mut e = -14_i32;
            let mut m = frac;
            while m & 0x400 == 0 {
                m <<= 1;
                e -= 1;
            }
            m &= 0x3ff;
            (sign << 31) | (((e + 127) as u32) << 23) | (m << 13)
        }
    } else if exp == 31 {
        (sign << 31) | 0x7f80_0000 | (frac << 13)
    } else {
        (sign << 31) | ((exp + 112) << 23) | (frac << 13)
    };
    f32::from_bits(bits)
}

fn write_uniform(queue: &wgpu::Queue, buffer: &wgpu::Buffer, values: [f32; 12]) {
    let mut bytes = [0_u8; 48];
    for (index, value) in values.iter().enumerate() {
        bytes[index * 4..index * 4 + 4].copy_from_slice(&value.to_le_bytes());
    }
    queue.write_buffer(buffer, 0, &bytes);
}
