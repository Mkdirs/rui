use crate::renderer::primitives::Primitive;
use crate::renderer::Renderer;

pub trait PipelineFactory {
    type Primitive: Primitive;
    fn create(renderer: &mut Renderer, texture_format: wgpu::TextureFormat, shader: &wgpu::ShaderModule) -> wgpu::RenderPipeline;
}

