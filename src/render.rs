//! Motor de render en GPU (wgpu) para la escena compuesta.
//!
//! Cada fotograma:
//! 1. La simulación de fluidos ([`FluidSim`]) inyecta los splats del puntero y
//!    avanza velocidad, presión y colorante en GPU.
//! 2. La escena compone pixel art + fuego + colorante (con sombreado tipo
//!    WebGL-Fluid-Simulation) en la textura del lienzo.
//! 3. La interfaz muestra esa textura como textura nativa de egui y, si NDI
//!    está activo, se lee a CPU para publicarla.

use crate::fluid::FluidSim;
use crate::font;
use crate::pointer::Splat;
use eframe::wgpu;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, mpsc};
use std::task::{Context, Poll, Wake, Waker};

/// Resolución de salida por defecto.
pub const DEFAULT_CANVAS: (u32, u32) = (1280, 720);

/// Parámetros visuales de la escena.
#[derive(Clone, Debug)]
pub struct FrameParams {
    /// Tamaño de cada bloque de pixel art, en píxeles de salida.
    pub pixel_size: f32,
    /// Niveles de color por canal (2 = posterizado fuerte).
    pub levels: f32,
    /// Activa la trama ordenada Bayer 4×4 al posterizar.
    pub dither: bool,
    /// Velocidad del ciclo de tono sobre la imagen (0 = desactivado).
    pub hue_cycle: f32,
    /// Intensidad del fuego (0 = apagado).
    pub fire_intensity: f32,
    /// Velocidad de la animación del fuego.
    pub fire_speed: f32,
    /// Paleta de fuego: 0 clásico, 1 verde, 2 azul.
    pub fire_palette: f32,
    /// Vida media del humo en segundos (controla la disipación del colorante).
    pub half_life: f32,
    /// Muestra el cartel LED (si hay texto no vacío).
    pub led_enabled: bool,
    /// Desplazamiento horizontal del cartel en celdas (crece con el tiempo).
    pub led_scroll_cells: f32,
    /// Tamaño de cada LED (celda) en píxeles de salida.
    pub led_size: f32,
    /// Color RGB del cartel LED (0..1).
    pub led_color: [f32; 3],
    /// Ancho de la tira de texto en celdas (incluye hueco de bucle).
    pub led_strip_width: f32,
    /// Intensidad de la lluvia digital (0 = apagada).
    pub rain_intensity: f32,
    /// Velocidad de la lluvia digital.
    pub rain_speed: f32,
    /// Tamaño de celda de la lluvia digital en píxeles de salida.
    pub rain_size: f32,
    /// Paleta de lluvia: 0 verde, 1 cian, 2 magenta.
    pub rain_palette: f32,
}

impl Default for FrameParams {
    fn default() -> Self {
        Self {
            pixel_size: 8.0,
            levels: 8.0,
            dither: false,
            hue_cycle: 0.0,
            fire_intensity: 0.0,
            fire_speed: 1.0,
            fire_palette: 0.0,
            half_life: 1.0,
            led_enabled: false,
            led_scroll_cells: 0.0,
            led_size: 14.0,
            led_color: [0.10, 0.85, 1.00],
            led_strip_width: 0.0,
            rain_intensity: 0.0,
            rain_speed: 1.0,
            rain_size: 14.0,
            rain_palette: 0.0,
        }
    }
}

struct LedStrip {
    _texture: wgpu::Texture,
    view: wgpu::TextureView,
}

struct Canvas {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
}

struct SourceImage {
    view: wgpu::TextureView,
    size: (u32, u32),
}

/// Motor de render sin dependencias de egui (también usable sin ventana).
pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    scene_pipeline: wgpu::RenderPipeline,
    scene_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    canvas: Canvas,
    canvas_size: (u32, u32),
    dummy_view: wgpu::TextureView,
    source: Option<SourceImage>,
    led: Option<LedStrip>,
    params_buffer: wgpu::Buffer,
    readback_buffer: wgpu::Buffer,
    fluid: FluidSim,
}

impl Renderer {
    /// Crea el motor sobre un dispositivo y cola ya inicializados.
    #[must_use]
    pub fn new(device: wgpu::Device, queue: wgpu::Queue) -> Option<Self> {
        let scene_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("visual-lab-scene-shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/scene.wgsl").into()),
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
        let sampler_entry = |binding: u32| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        };
        let scene_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("visual-lab-scene-layout"),
            entries: &[
                texture_entry(0),
                sampler_entry(1),
                texture_entry(2),
                sampler_entry(3),
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(112),
                    },
                    count: None,
                },
                texture_entry(5),
            ],
        });
        let scene_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("visual-lab-scene-pipeline-layout"),
                bind_group_layouts: &[Some(&scene_layout)],
                immediate_size: 0,
            });
        let scene_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("visual-lab-scene-pipeline"),
            layout: Some(&scene_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &scene_shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &scene_shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("visual-lab-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });

        let (canvas_texture, canvas_view) = create_target(
            &device,
            DEFAULT_CANVAS.0,
            DEFAULT_CANVAS.1,
            "visual-lab-canvas",
        );

        let dummy_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("visual-lab-dummy"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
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
            &[0, 0, 0, 0],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4),
                rows_per_image: Some(1),
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        let dummy_view = dummy_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let params_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("visual-lab-params"),
            size: 112,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let readback_buffer = create_readback_buffer(&device, DEFAULT_CANVAS);
        let fluid = FluidSim::new(device.clone(), queue.clone())?;

        Some(Self {
            device,
            queue,
            scene_pipeline,
            scene_layout,
            sampler,
            canvas: Canvas {
                texture: canvas_texture,
                view: canvas_view,
            },
            canvas_size: DEFAULT_CANVAS,
            dummy_view,
            source: None,
            led: None,
            params_buffer,
            readback_buffer,
            fluid,
        })
    }

    /// Textura final del lienzo, lista para registrar en egui.
    #[must_use]
    pub fn canvas_view(&self) -> &wgpu::TextureView {
        &self.canvas.view
    }

    /// Tamaño actual del lienzo en píxeles.
    #[must_use]
    pub fn canvas_size(&self) -> (u32, u32) {
        self.canvas_size
    }

    /// Cambia la resolución del lienzo (recrea textura y buffer de lectura).
    pub fn resize(&mut self, width: u32, height: u32) {
        let width = width.max(2);
        let height = height.max(2);
        if self.canvas_size == (width, height) {
            return;
        }
        let (texture, view) = create_target(&self.device, width, height, "visual-lab-canvas");
        self.canvas = Canvas { texture, view };
        self.canvas_size = (width, height);
        self.readback_buffer = create_readback_buffer(&self.device, (width, height));
    }

    /// Sube una imagen RGBA8 como fuente del pixel art.
    pub fn set_source_image(&mut self, image: &image::RgbaImage) {
        let (width, height) = image.dimensions();
        if width == 0 || height == 0 {
            self.clear_source_image();
            return;
        }
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("visual-lab-source"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            image.as_raw(),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.source = Some(SourceImage {
            view,
            size: (width, height),
        });
    }

    /// Quita la imagen fuente y vuelve al fondo continuo.
    pub fn clear_source_image(&mut self) {
        self.source = None;
    }

    /// Sube la tira de texto 5×7 del cartel LED (texto vacío lo desactiva).
    pub fn set_led_text(&mut self, text: &str) {
        if text.trim().is_empty() {
            self.led = None;
            return;
        }
        let (width, data) = font::build_strip(text);
        if width == 0 {
            self.led = None;
            return;
        }
        let height = font::GLYPH_ROWS as u32;
        // Queue::write_texture exige bytes_per_row múltiplo de la alineación de copia.
        let stride = (width as usize).div_ceil(256) * 256;
        let mut padded = vec![0_u8; stride * height as usize];
        for row in 0..height as usize {
            let src = row * width as usize;
            let dst = row * stride;
            padded[dst..dst + width as usize].copy_from_slice(&data[src..src + width as usize]);
        }
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("visual-lab-led-text"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &padded,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(stride as u32),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.led = Some(LedStrip {
            _texture: texture,
            view,
        });
    }

    /// Vacía el fluido (velocidad y colorante) para empezar de cero.
    pub fn clear_fluid(&mut self) {
        self.fluid.clear();
    }

    /// Diagnóstico: media y máximo del colorante actual (pruebas).
    #[must_use]
    pub fn debug_dye_stats(&self) -> Option<(f32, f32)> {
        self.fluid.debug_dye_stats()
    }

    /// Renderiza un fotograma completo: fluidos + escena compuesta.
    ///
    /// `splats` son los splats del puntero de este fotograma; `radius` es el
    /// radio en unidades del simulador (0.25 = valor por defecto original).
    pub fn render(
        &mut self,
        params: &FrameParams,
        time: f32,
        dt: f32,
        splats: &[Splat],
        radius: f32,
    ) {
        let uniform = params_bytes(
            params,
            self.canvas_size,
            time,
            self.source.as_ref().map(|s| s.size),
        );
        self.queue.write_buffer(&self.params_buffer, 0, &uniform);

        // 1. Fluidos: splats del puntero y avance de la simulación.
        if !splats.is_empty() {
            self.fluid.splat(splats, radius);
        }
        let dye_dissipation = std::f32::consts::LN_2 / params.half_life.max(0.05);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("visual-lab-encoder"),
            });
        self.fluid
            .step(&mut encoder, dt.clamp(0.001, 0.1), dye_dissipation);

        // 2. Escena compuesta hacia el lienzo (pixel art + fuego + colorante).
        let source_view = self
            .source
            .as_ref()
            .map_or(&self.dummy_view, |source| &source.view);
        let led_view = self.led.as_ref().map_or(&self.dummy_view, |led| &led.view);
        let scene_bind = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("visual-lab-scene-bind"),
            layout: &self.scene_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(source_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(self.fluid.dye_view()),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: self.params_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::TextureView(led_view),
                },
            ],
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("visual-lab-scene-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.canvas.view,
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
            pass.set_pipeline(&self.scene_pipeline);
            pass.set_bind_group(0, &scene_bind, &[]);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit([encoder.finish()]);
    }

    /// Lee el lienzo a CPU como RGBA8 sin relleno entre filas.
    ///
    /// Es síncrono (espera a la GPU); se usa para enviar por NDI y en pruebas.
    #[must_use]
    pub fn readback(&self) -> Option<Vec<u8>> {
        let (width, height) = self.canvas_size;
        let unpadded = (width * 4) as usize;
        let padded = padded_row_bytes(width);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("visual-lab-readback-encoder"),
            });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &self.canvas.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &self.readback_buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded as u32),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit([encoder.finish()]);

        let (sender, receiver) = mpsc::channel();
        self.readback_buffer
            .map_async(wgpu::MapMode::Read, .., move |result| {
                let _ = sender.send(result);
            });
        self.device.poll(wgpu::PollType::wait_indefinitely()).ok()?;
        receiver.recv().ok()?.ok()?;
        let bytes = {
            let mapped = self.readback_buffer.slice(..).get_mapped_range().ok()?;
            let mut out = Vec::with_capacity(unpadded * height as usize);
            for row in 0..height as usize {
                let start = row * padded;
                out.extend_from_slice(&mapped[start..start + unpadded]);
            }
            out
        };
        self.readback_buffer.unmap();
        Some(bytes)
    }

    /// Crea un motor sin ventana (autodiagnóstico y pruebas GPU).
    #[must_use]
    pub fn headless() -> Option<(Self, String)> {
        let instance = wgpu::Instance::default();
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .ok()?;
        let info = adapter.get_info();
        let (device, queue) =
            block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()?;
        let renderer = Self::new(device, queue)?;
        Some((renderer, format!("{} ({:?})", info.name, info.backend)))
    }
}

fn padded_row_bytes(width: u32) -> usize {
    let unpadded = (width * 4) as usize;
    unpadded.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as usize)
        * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as usize
}

fn create_readback_buffer(device: &wgpu::Device, size: (u32, u32)) -> wgpu::Buffer {
    let padded = padded_row_bytes(size.0);
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("visual-lab-readback"),
        size: (padded * size.1 as usize) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    })
}

fn create_target(
    device: &wgpu::Device,
    width: u32,
    height: u32,
    label: &str,
) -> (wgpu::Texture, wgpu::TextureView) {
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
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    (texture, view)
}

/// Uniformes del shader de escena: siete `vec4<f32>` (112 bytes).
fn params_bytes(
    params: &FrameParams,
    canvas: (u32, u32),
    time: f32,
    source: Option<(u32, u32)>,
) -> [u8; 112] {
    let (source_w, source_h) = source.unwrap_or((1, 1));
    let values = [
        canvas.0 as f32,
        canvas.1 as f32,
        time,
        if source.is_some() { 1.0 } else { 0.0 },
        params.pixel_size,
        params.levels,
        if params.dither { 1.0 } else { 0.0 },
        params.hue_cycle,
        params.fire_intensity,
        params.fire_speed,
        params.fire_palette,
        0.0,
        source_w as f32,
        source_h as f32,
        source_w as f32 / source_h.max(1) as f32,
        0.0,
        if params.led_enabled { 1.0 } else { 0.0 },
        params.led_scroll_cells,
        params.led_size,
        0.0,
        params.led_color[0],
        params.led_color[1],
        params.led_color[2],
        params.led_strip_width,
        params.rain_intensity,
        params.rain_speed,
        params.rain_size,
        params.rain_palette,
    ];
    let mut bytes = [0_u8; 112];
    for (index, value) in values.iter().enumerate() {
        bytes[index * 4..index * 4 + 4].copy_from_slice(&value.to_le_bytes());
    }
    bytes
}

/// Ejecutor mínimo para las llamadas asíncronas de wgpu sin ventana.
fn block_on<F: Future>(future: F) -> F::Output {
    struct ThreadWake {
        thread: std::thread::Thread,
    }
    impl Wake for ThreadWake {
        fn wake(self: Arc<Self>) {
            self.thread.unpark();
        }
        fn wake_by_ref(self: &Arc<Self>) {
            self.thread.unpark();
        }
    }
    let mut future = Pin::from(Box::new(future));
    let waker = Waker::from(Arc::new(ThreadWake {
        thread: std::thread::current(),
    }));
    let mut context = Context::from_waker(&waker);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return output,
            Poll::Pending => std::thread::park(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn params_bytes_layout_matches_shader() {
        let params = FrameParams {
            fire_intensity: 0.75,
            half_life: 1.0,
            ..FrameParams::default()
        };
        let bytes = params_bytes(&params, (1280, 720), 2.0, Some((640, 480)));
        let read =
            |index: usize| f32::from_le_bytes(bytes[index * 4..index * 4 + 4].try_into().unwrap());
        assert_eq!(read(0), 1280.0);
        assert_eq!(read(1), 720.0);
        assert_eq!(read(2), 2.0);
        assert_eq!(read(3), 1.0);
        assert_eq!(read(4), 8.0);
        assert_eq!(read(8), 0.75);
        assert_eq!(read(14), 640.0 / 480.0);
        assert_eq!(read(16), 0.0);
        assert_eq!(read(20), 0.10);
        assert_eq!(read(23), 0.0);
        assert_eq!(read(24), 0.0);
    }

    #[test]
    fn params_bytes_encode_led_and_rain() {
        let params = FrameParams {
            led_enabled: true,
            led_scroll_cells: 3.5,
            led_size: 12.0,
            led_color: [0.2, 0.4, 0.6],
            led_strip_width: 160.0,
            rain_intensity: 0.8,
            rain_speed: 1.5,
            rain_size: 10.0,
            rain_palette: 2.0,
            ..FrameParams::default()
        };
        let bytes = params_bytes(&params, (1280, 720), 1.0, None);
        let read =
            |index: usize| f32::from_le_bytes(bytes[index * 4..index * 4 + 4].try_into().unwrap());
        assert_eq!(read(16), 1.0);
        assert_eq!(read(17), 3.5);
        assert_eq!(read(18), 12.0);
        assert_eq!(read(20), 0.2);
        assert_eq!(read(23), 160.0);
        assert_eq!(read(24), 0.8);
        assert_eq!(read(25), 1.5);
        assert_eq!(read(26), 10.0);
        assert_eq!(read(27), 2.0);
    }
}
