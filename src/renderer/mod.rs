use std::sync::Arc;
use wgpu::util::DeviceExt;
use winit::window::Window;

#[derive(Debug)]
pub struct Renderer {
    pub surface: wgpu::Surface<'static>,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub config: wgpu::SurfaceConfiguration,
    pub is_surface_configured: bool,
    quad_pipeline: wgpu::RenderPipeline,
}

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct VertexData {
    position: [f32; 3],
    color: [f32; 4],
}

impl VertexData {
    fn buffer_layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: size_of::<Self>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x3,
                    offset: 0,
                    shader_location: 0
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x4,
                    offset: 0 + size_of::<[f32;3]>() as wgpu::BufferAddress,
                    shader_location: 1
                }
            ],
        }
    }
}

impl Renderer {
    pub async fn new(window: Arc<Window>) -> anyhow::Result<Self> {
        let size = window.inner_size();

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            flags: Default::default(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
            display: None
        });

        let surface = instance.create_surface(window.clone())?;

        let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::default(),
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
            apply_limit_buckets: true
        }).await?;

        let (device, queue) = adapter.request_device(&wgpu::DeviceDescriptor {
            label: None,
            required_features: wgpu::Features::empty(),
            experimental_features: wgpu::ExperimentalFeatures::default(),
            required_limits: wgpu::Limits::default(),
            memory_hints: Default::default(),
            trace: wgpu::Trace::Off
        }).await?;

        let surface_caps = surface.get_capabilities(&adapter);

        let surface_format = surface_caps.formats.iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto
        };

        let box_pipeline = Self::create_quad_pipeline(&device, config.format);

        Ok(Self {
            surface,
            config,
            device,
            queue,
            quad_pipeline: box_pipeline,
            is_surface_configured: false,
        })
    }

    pub fn begin(&self, callback: impl FnOnce(&mut wgpu::CommandEncoder, &wgpu::SurfaceTexture)) {
        let output = if let Some(output) = self.output() {
            output
        } else {return;};

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Command Encoder"),
        });

        callback(&mut encoder, &output);

        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(output);
    }

    pub fn begin_render_pass(&self, label: impl AsRef<str>, output: &wgpu::SurfaceTexture, encoder: &mut wgpu::CommandEncoder, callback: impl FnOnce(&mut wgpu::RenderPass)) {
        let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some(label.as_ref()),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &output.texture.create_view(&wgpu::TextureViewDescriptor::default()),
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 1.0,
                        g: 1.0,
                        b: 1.0,
                        a: 1.0
                    }),
                    store: wgpu::StoreOp::Store
                }
            })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None
        });

        callback(&mut render_pass);
    }

    pub fn draw_quad(&self, pos: (f32, f32), size: (f32, f32), color: [f32; 4], render_pass: &mut wgpu::RenderPass) {
        //0     3
        //
        //1     2

        let origin = (-1.0, 1.0);// top left
        let (width, height) = self.relative_to_screen(size);
        let (x, y) = self.relative_to_screen(pos);

        let pos: (f32, f32) = (origin.0 + x, origin.1 - y);

        let vertices: &[VertexData] = &[
            //v0
            VertexData {
                position: [pos.0, pos.1, 0.0],
                color,
            },
            //v1
            VertexData {
                position: [pos.0, pos.1 - height, 0.0],
                color,
            },
            //v2
            VertexData {
                position: [pos.0 + width, pos.1 - height, 0.0],
                color,
            },
            // v3
            VertexData {
                position: [pos.0 + width, pos.1, 0.0],
                color,
            }
        ];

        let vertex_buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Box Vertex Buffer"),
            usage: wgpu::BufferUsages::VERTEX,
            contents: &bytemuck::cast_slice(vertices),
        });

        let indices: &[u16] = &[
            0, 1, 2,
            2, 3, 0,
        ];
        let index_buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Box Index Buffer"),
            usage: wgpu::BufferUsages::INDEX,
            contents: &bytemuck::cast_slice(indices)
        });

        render_pass.set_pipeline(&self.quad_pipeline);
        render_pass.set_vertex_buffer(0, vertex_buffer.slice(..));
        render_pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint16);
        render_pass.draw_indexed(0..indices.len() as u32, 0, 0..1);
    }

    pub fn output(&self) -> Option<wgpu::SurfaceTexture> {
        match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(texture) => Some(texture),
            wgpu::CurrentSurfaceTexture::Suboptimal(texture) => Some(texture),
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                None
            },
            _ => None
        }
    }

    /// Transform absolute pixel coordinates where (0,0) is the top left corner and right is +x and down is +y
    ///
    /// to screen coordinates (-1 to 1) where (0,0) is the center and right is +x and down is -y
    pub fn relative_to_screen(&self, pos: (f32, f32)) -> (f32, f32) {
        let pixel_unit = (2.0 / self.config.width as f32, 2.0 / self.config.height as f32);
        (pixel_unit.0 * pos.0, pixel_unit.1 * pos.1)
    }

    fn create_quad_pipeline(device: &wgpu::Device, texture_format: wgpu::TextureFormat) -> wgpu::RenderPipeline {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });

        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Box Pipeline Layout"),
            immediate_size: 0,
            bind_group_layouts: &[]
        });

        let buffer_layout = VertexData::buffer_layout();

        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Box Render Pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[
                    Some(buffer_layout),
                ],
                compilation_options: wgpu::PipelineCompilationOptions::default()
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: texture_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default()
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false
            },
            multiview_mask: None,
            cache: None
        })
    }
}