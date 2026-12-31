pub mod base;

use std::fmt::Debug;
use crate::renderer::{Renderer};

pub trait VertexData: bytemuck::Pod + bytemuck::Zeroable {
    fn buffer_layout<'a>() -> wgpu::VertexBufferLayout<'a>;
}


pub trait Primitive: Debug {
    fn render(&self, renderer: &Renderer, render_pass: &mut wgpu::RenderPass);
}