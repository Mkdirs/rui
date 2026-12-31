pub mod primitives;
pub mod pipeline;

use std::any::TypeId;
use std::collections::HashMap;
use std::sync::Arc;
use wgpu::{ShaderModule, ShaderSource};
use wgpu::util::DeviceExt;
use winit::window::Window;
use crate::renderer::pipeline::PipelineFactory;
use crate::renderer::primitives::{Primitive};
use crate::renderer::primitives::base::BasePipeline;

#[derive(Debug)]
pub struct Renderer {
    pub surface: wgpu::Surface<'static>,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub config: wgpu::SurfaceConfiguration,
    pub is_surface_configured: bool,
    shaders: HashMap<String, ShaderModule>,
    pipelines: HashMap<TypeId, wgpu::RenderPipeline>,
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
        
        let mut renderer = Self {
            surface,
            config,
            device,
            queue,
            shaders: Default::default(),
            pipelines: Default::default(),
            is_surface_configured: false,
        };
        
        renderer.add_pipeline::<BasePipeline>(
            "base_shader",
            ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        );

        Ok(renderer)
    }

    pub(crate) fn begin(&self, callback: impl FnOnce(&mut wgpu::CommandEncoder, &wgpu::SurfaceTexture)) {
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

    pub(crate) fn begin_render_pass(&self, label: impl AsRef<str>, output: &wgpu::SurfaceTexture, encoder: &mut wgpu::CommandEncoder, callback: impl FnOnce(&mut wgpu::RenderPass)) {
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
    

    pub fn add_pipeline<F: PipelineFactory<Primitive=impl Primitive + 'static>>(&mut self, shader_label: &str, shader_source: ShaderSource) {
        let module = self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(shader_label),
            source: shader_source
        });
        
        self.pipelines.insert(TypeId::of::<F::Primitive>(), F::create(&self, self.config.format, &module));
        self.shaders.insert(shader_label.to_string(), module);
    }

    pub fn get_pipeline<P: Primitive + 'static>(&self) -> Option<&wgpu::RenderPipeline> {
        self.pipelines.get(&TypeId::of::<P>())
    }
    
    pub fn create_buffer<T: bytemuck::Pod>(&self, label: &str, usage: wgpu::BufferUsages, contents: &[T]) -> wgpu::Buffer {
        self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            usage,
            contents: bytemuck::cast_slice(contents),
        })
    }
    
    pub fn create_pipeline_layout(&self, descriptor: &wgpu::PipelineLayoutDescriptor) -> wgpu::PipelineLayout {
        self.device.create_pipeline_layout(descriptor)
    }
    
    pub fn create_pipeline(&self, descriptor: &wgpu::RenderPipelineDescriptor) -> wgpu::RenderPipeline {
        self.device.create_render_pipeline(descriptor)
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
}