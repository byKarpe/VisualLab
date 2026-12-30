//! Motor de render en GPU (wgpu) para la escena compuesta.
//!
//! Cada fotograma:
//! 1. La simulación de fluidos ([`FluidSim`]) inyecta los splats del puntero y
//!    de los emisores automáticos, y avanza velocidad, presión y colorante en GPU.
//! 2. La escena compone pixel art, aurora, estrellas, agua, fuego con chispas,
//!    humo de colores, burbujas, logo animado, generador de textos y lluvia
//!    digital (con caleidoscopio opcional) en la textura del lienzo.
//! 3. La interfaz muestra esa textura en la vista previa y en la salida virtual
//!    HDMI/DP, y si NDI o RTMP están activos se lee a CPU una sola vez para
//!    enviarla a las salidas de red.

use crate::fluid::{CURL_STRENGTH, FluidSim};
use crate::font;
use crate::pointer::Splat;
use eframe::wgpu;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, mpsc};
use std::task::{Context, Poll, Wake, Waker};

/// Resolución de salida por defecto.
pub const DEFAULT_CANVAS: (u32, u32) = (1280, 720);

/// Tamaño del buffer de uniformes de la escena (16 × `vec4<f32>`).
const PARAMS_BYTES: usize = 256;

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
    /// Paleta de fuego: 0 clásico, 1 verde, 2 azul, 3 violeta.
    pub fire_palette: f32,
    /// Intensidad de las chispas/brasas ascendentes del fuego (0..1).
    pub fire_sparks: f32,
    /// Vida media del humo en segundos (controla la disipación del colorante).
    pub half_life: f32,
    /// Fuerza de vorticidad (remolinos) del humo.
    pub smoke_curl: f32,
    /// Muestra el texto generado (si hay texto no vacío).
    pub led_enabled: bool,
    /// Desplazamiento horizontal del texto en celdas (crece con el tiempo).
    pub led_scroll_cells: f32,
    /// Tamaño de cada celda del texto en píxeles de salida.
    pub led_size: f32,
    /// Estilo visual del texto: 0 LED, 1 Neón, 2 Título, 3 Onda, 4 Glitch.
    pub text_style: f32,
    /// Color RGB del texto (0..1).
    pub led_color: [f32; 3],
    /// Ancho de la tira de texto en celdas (incluye hueco de bucle).
    pub led_strip_width: f32,
    /// Posición vertical del texto (0.1..0.9).
    pub text_pos_y: f32,
    /// Opacidad del fondo oscuro detrás del texto (0 = sin fondo, 1 = opaco).
    pub text_bg_opacity: f32,
    /// Animación del texto: 0 Deslizar, 1 Fijo, 2 Pulso, 3 Onda, 4 Rebote.
    pub text_anim: f32,
    /// Intensidad de brillo / halo del texto (0..2).
    pub text_glow: f32,
    /// Color superior del fondo por defecto del lienzo (RGB 0..1).
    pub backdrop_top: [f32; 3],
    /// Color inferior del fondo por defecto del lienzo (RGB 0..1).
    pub backdrop_bottom: [f32; 3],
    /// Intensidad de la lluvia digital (0 = apagada).
    pub rain_intensity: f32,
    /// Velocidad de la lluvia digital.
    pub rain_speed: f32,
    /// Tamaño de celda de la lluvia digital en píxeles de salida.
    pub rain_size: f32,
    /// Paleta de lluvia: 0 verde, 1 cian, 2 magenta.
    pub rain_palette: f32,
    /// Intensidad del sistema de burbujas (0 = apagado).
    pub bubbles_intensity: f32,
    /// Densidad de burbujas (0.2..2.0).
    pub bubbles_density: f32,
    /// Velocidad de ascenso de las burbujas.
    pub bubbles_speed: f32,
    /// Escala de tamaño de las burbujas.
    pub bubbles_size: f32,
    /// Paleta de burbujas: 0 iridiscente, 1 cian, 2 magenta, 3 dorado, 4 arcoíris.
    pub bubbles_palette: f32,
    /// Intensidad del sistema de agua (0 = apagado).
    pub water_intensity: f32,
    /// Velocidad de las ondas y cáusticas de agua.
    pub water_speed: f32,
    /// Escala de las ondas de agua.
    pub water_scale: f32,
    /// Fuerza de refracción / distorsión del agua sobre el fondo (0..1).
    pub water_refraction: f32,
    /// Paleta del agua: 0 océano, 1 turquesa, 2 neón, 3 cristal.
    pub water_palette: f32,
    /// Nivel vertical del agua (0.2..1.0; 1.0 = pantalla completa).
    pub water_level: f32,
    /// Muestra el logo animado (si hay imagen de logo cargada).
    pub logo_enabled: bool,
    /// Escala del logo (0.1..1.5).
    pub logo_scale: f32,
    /// Velocidad de animación del logo.
    pub logo_speed: f32,
    /// Animación del logo: 0 fijo, 1 pulso, 2 flotar, 3 rotar 2D, 4 giro 3D, 5 rebote, 6 glitch.
    pub logo_anim: f32,
    /// Posición horizontal normalizada del logo (0..1).
    pub logo_pos_x: f32,
    /// Posición vertical normalizada del logo (0..1).
    pub logo_pos_y: f32,
    /// Opacidad del logo (0..1).
    pub logo_opacity: f32,
    /// Brillo de borde del logo (0..1).
    pub logo_glow: f32,
    /// Intensidad de aurora / plasma (0 = apagado).
    pub aurora_intensity: f32,
    /// Velocidad de aurora / plasma.
    pub aurora_speed: f32,
    /// Paleta de aurora: 0 boreal, 1 synthwave, 2 solar.
    pub aurora_palette: f32,
    /// Intensidad del túnel estelar / warp (0 = apagado).
    pub stars_intensity: f32,
    /// Velocidad del túnel estelar.
    pub stars_speed: f32,
    /// Paleta de estrellas: 0 blanco, 1 cian, 2 arcoíris.
    pub stars_palette: f32,
    /// Segmentos de caleidoscopio (0 = apagado, 4..12 = activo).
    pub kaleido_segments: f32,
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
            fire_sparks: 0.4,
            half_life: 1.0,
            smoke_curl: CURL_STRENGTH,
            led_enabled: false,
            led_scroll_cells: 0.0,
            led_size: 14.0,
            text_style: 0.0,
            led_color: [0.10, 0.85, 1.00],
            led_strip_width: 0.0,
            text_pos_y: 0.5,
            text_bg_opacity: 0.58,
            text_anim: 0.0,
            text_glow: 1.0,
            backdrop_top: [0.086, 0.043, 0.180],
            backdrop_bottom: [0.169, 0.078, 0.337],
            rain_intensity: 0.0,
            rain_speed: 1.0,
            rain_size: 14.0,
            rain_palette: 0.0,
            bubbles_intensity: 0.0,
            bubbles_density: 1.0,
            bubbles_speed: 1.0,
            bubbles_size: 1.0,
            bubbles_palette: 0.0,
            water_intensity: 0.0,
            water_speed: 1.0,
            water_scale: 1.2,
            water_refraction: 0.55,
            water_palette: 0.0,
            water_level: 1.0,
            logo_enabled: false,
            logo_scale: 0.45,
            logo_speed: 1.0,
            logo_anim: 1.0,
            logo_pos_x: 0.5,
            logo_pos_y: 0.5,
            logo_opacity: 1.0,
            logo_glow: 0.35,
            aurora_intensity: 0.0,
            aurora_speed: 1.0,
            aurora_palette: 0.0,
            stars_intensity: 0.0,
            stars_speed: 1.0,
            stars_palette: 0.0,
            kaleido_segments: 0.0,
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
    _texture: wgpu::Texture,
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
    logo: Option<SourceImage>,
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
                        min_binding_size: wgpu::BufferSize::new(PARAMS_BYTES as u64),
                    },
                    count: None,
                },
                texture_entry(5),
                texture_entry(6),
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
            size: PARAMS_BYTES as u64,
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
            logo: None,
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
        self.source = self.upload_rgba_image(image, "visual-lab-source");
    }

    /// Quita la imagen fuente y vuelve al fondo continuo.
    pub fn clear_source_image(&mut self) {
        self.source = None;
    }

    /// Sube un logo RGBA8 (con soporte de transparencia) para animarlo sobre la escena.
    pub fn set_logo_image(&mut self, image: &image::RgbaImage) {
        self.logo = self.upload_rgba_image(image, "visual-lab-logo");
    }

    /// Quita el logo actual.
    pub fn clear_logo_image(&mut self) {
        self.logo = None;
    }

    fn upload_rgba_image(&self, image: &image::RgbaImage, label: &str) -> Option<SourceImage> {
        let (width, height) = image.dimensions();
        if width == 0 || height == 0 {
            return None;
        }
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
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
        Some(SourceImage {
            _texture: texture,
            view,
            size: (width, height),
        })
    }

    /// Sube la tira de texto 5×7 del generador de textos (texto vacío lo desactiva).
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
            self.logo.as_ref().map(|l| l.size),
        );
        self.queue.write_buffer(&self.params_buffer, 0, &uniform);

        // 1. Fluidos: splats del puntero/emisores y avance de la simulación.
        if !splats.is_empty() {
            self.fluid.splat(splats, radius);
        }
        let dye_dissipation = std::f32::consts::LN_2 / params.half_life.max(0.05);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("visual-lab-encoder"),
            });
        self.fluid.step(
            &mut encoder,
            dt.clamp(0.001, 0.1),
            dye_dissipation,
            params.smoke_curl,
        );

        // 2. Escena compuesta hacia el lienzo.
        let source_view = self
            .source
            .as_ref()
            .map_or(&self.dummy_view, |source| &source.view);
        let led_view = self.led.as_ref().map_or(&self.dummy_view, |led| &led.view);
        let logo_view = self
            .logo
            .as_ref()
            .map_or(&self.dummy_view, |logo| &logo.view);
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
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: wgpu::BindingResource::TextureView(logo_view),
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
    /// Es síncrono (espera a la GPU); se usa para enviar por NDI/RTMP y en pruebas.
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

/// Uniformes del shader de escena: dieciséis `vec4<f32>` (256 bytes).
fn params_bytes(
    params: &FrameParams,
    canvas: (u32, u32),
    time: f32,
    source: Option<(u32, u32)>,
    logo: Option<(u32, u32)>,
) -> [u8; PARAMS_BYTES] {
    let (source_w, source_h) = source.unwrap_or((1, 1));
    let (logo_w, logo_h) = logo.unwrap_or((1, 1));
    let logo_active = params.logo_enabled && logo.is_some();
    let values = [
        // 0: canvas
        canvas.0 as f32,
        canvas.1 as f32,
        time,
        if source.is_some() { 1.0 } else { 0.0 },
        // 1: pixel
        params.pixel_size,
        params.levels,
        if params.dither { 1.0 } else { 0.0 },
        params.hue_cycle,
        // 2: fire
        params.fire_intensity,
        params.fire_speed,
        params.fire_palette,
        params.fire_sparks,
        // 3: image + kaleido
        source_w as f32,
        source_h as f32,
        source_w as f32 / source_h.max(1) as f32,
        params.kaleido_segments,
        // 4: led_a (texto)
        if params.led_enabled { 1.0 } else { 0.0 },
        params.led_scroll_cells,
        params.led_size,
        params.text_style,
        // 5: led_b (texto color + strip width)
        params.led_color[0],
        params.led_color[1],
        params.led_color[2],
        params.led_strip_width,
        // 6: led_c (texto pos_y, opacidad fondo, anim, glow)
        params.text_pos_y,
        params.text_bg_opacity.clamp(0.0, 1.0),
        params.text_anim,
        params.text_glow,
        // 7: rain
        params.rain_intensity,
        params.rain_speed,
        params.rain_size,
        params.rain_palette,
        // 8: bubbles
        params.bubbles_intensity,
        params.bubbles_density,
        params.bubbles_speed,
        params.bubbles_size,
        // 9: bubbles_b + backdrop_top rgb
        params.bubbles_palette,
        params.backdrop_top[0],
        params.backdrop_top[1],
        params.backdrop_top[2],
        // 10: water
        params.water_intensity,
        params.water_speed,
        params.water_scale,
        params.water_refraction,
        // 11: water_b + backdrop_bottom rg
        params.water_palette,
        params.water_level,
        params.backdrop_bottom[0],
        params.backdrop_bottom[1],
        // 12: logo_a
        if logo_active { 1.0 } else { 0.0 },
        params.logo_scale,
        params.logo_speed,
        params.logo_anim,
        // 13: logo_b
        params.logo_pos_x,
        params.logo_pos_y,
        params.logo_opacity,
        logo_w as f32 / logo_h.max(1) as f32,
        // 14: extra_a (aurora + stars)
        params.aurora_intensity,
        params.aurora_speed,
        params.aurora_palette,
        params.stars_intensity,
        // 15: extra_b (stars + logo_glow + backdrop_bottom b)
        params.stars_speed,
        params.stars_palette,
        params.logo_glow,
        params.backdrop_bottom[2],
    ];
    let mut bytes = [0_u8; PARAMS_BYTES];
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
        let bytes = params_bytes(&params, (1280, 720), 2.0, Some((640, 480)), None);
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
        assert_eq!(read(28), 0.0);
    }

    #[test]
    fn params_bytes_encode_new_effects() {
        let params = FrameParams {
            led_enabled: true,
            led_scroll_cells: 3.5,
            led_size: 12.0,
            text_style: 1.0,
            led_color: [0.2, 0.4, 0.6],
            led_strip_width: 160.0,
            text_pos_y: 0.25,
            text_bg_opacity: 0.0,
            text_anim: 3.0,
            text_glow: 1.5,
            rain_intensity: 0.8,
            bubbles_intensity: 0.7,
            bubbles_palette: 2.0,
            water_intensity: 0.6,
            water_level: 0.5,
            logo_enabled: true,
            logo_scale: 0.6,
            logo_anim: 4.0,
            aurora_intensity: 0.9,
            stars_intensity: 0.5,
            kaleido_segments: 6.0,
            ..FrameParams::default()
        };
        let bytes = params_bytes(&params, (1280, 720), 1.0, None, Some((400, 200)));
        let read =
            |index: usize| f32::from_le_bytes(bytes[index * 4..index * 4 + 4].try_into().unwrap());
        assert_eq!(read(15), 6.0);
        assert_eq!(read(16), 1.0);
        assert_eq!(read(19), 1.0);
        assert_eq!(read(24), 0.25);
        assert_eq!(read(25), 0.0);
        assert_eq!(read(26), 3.0);
        assert_eq!(read(27), 1.5);
        assert_eq!(read(28), 0.8);
        assert_eq!(read(32), 0.7);
        assert_eq!(read(36), 2.0);
        assert_eq!(read(40), 0.6);
        assert_eq!(read(45), 0.5);
        assert_eq!(read(48), 1.0);
        assert_eq!(read(49), 0.6);
        assert_eq!(read(51), 4.0);
        assert_eq!(read(55), 2.0);
        assert_eq!(read(56), 0.9);
        assert_eq!(read(59), 0.5);
    }
}
