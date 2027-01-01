use wgpu::{RenderPass, RenderPipeline, RenderPipelineDescriptor, ShaderModule, TextureFormat};
use crate::{Element, FromElement};
use crate::renderer::pipeline::PipelineFactory;
use crate::renderer::primitives::{Primitive, VertexData};
use crate::renderer::Renderer;
use crate::renderer::texture::Texture;

#[repr(C)]
#[derive(Debug, Default, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 3],
    color: [f32; 4],
    tex_coords: [f32; 2]
}


#[derive(Debug, Default)]
pub struct Base {
    texture: String,
    vertices: [Vertex; 4]
}

impl VertexData for Vertex {
    fn buffer_layout<'a>() -> wgpu::VertexBufferLayout<'a> {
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
                    offset: 0 + size_of::<[f32; 3]>() as wgpu::BufferAddress,
                    shader_location: 1
                },

                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x2,
                    offset: size_of::<[f32; 3]>() as wgpu::BufferAddress + size_of::<[f32; 4]>() as wgpu::BufferAddress,
                    shader_location: 2
                }
            ]
        }
    }
}

impl Primitive for Base {
    fn render(&self, renderer: &Renderer, render_pass: &mut RenderPass) {
        let indices: &[u16] = &[
            0, 1, 2,
            2, 3, 0,
        ];
        
        let vertex_buffer = renderer.create_buffer(
            "Base Vertex Buffer",
            wgpu::BufferUsages::VERTEX,
            &self.vertices
        );
        
        let index_buffer = renderer.create_buffer(
            "Base Index Buffer",
            wgpu::BufferUsages::INDEX,
            indices
        );
        
        let pipeline = renderer.get_pipeline::<Self>()
            .expect("Could not get pipeline");

        let atlas = renderer.get_texture(&self.texture)
            .unwrap_or(renderer.get_blank_texture());
        
        render_pass.set_pipeline(pipeline);
        render_pass.set_bind_group(0, &atlas.bind_group, &[]);
        render_pass.set_vertex_buffer(0, vertex_buffer.slice(..));
        render_pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint16);
        render_pass.draw_indexed(0..indices.len() as u32, 0, 0..1);
    }
    
}

impl FromElement for Base {
    fn from_element(element: &impl Element, renderer: &Renderer) -> Self {
        let origin = (-1.0, 1.0);// top left

        let (x, y) = renderer.relative_to_screen((element.position().x, element.position().y));
        let (width, height) = renderer.relative_to_screen((element.width(), element.height()));
        let color = element.color();

        let pos = (origin.0 + x, origin.1 - y);
        let uvs = element.background_image().uvs;

        // 0    3
        //
        // 1    2
        let vertices = [
            Vertex {
                position: [pos.0, pos.1, 0.0],
                color,
                tex_coords: [uvs.u_min, uvs.v_min]
            },

            Vertex {
                position: [pos.0, pos.1 - height, 0.0],
                color,
                tex_coords: [uvs.u_min, uvs.v_max]
            },

            Vertex {
                position: [pos.0 + width, pos.1 - height, 0.0],
                color,
                tex_coords: [uvs.u_max, uvs.v_max]
            },

            Vertex {
                position: [pos.0 + width, pos.1, 0.0],
                color,
                tex_coords: [uvs.u_max, uvs.v_min]
            }
        ];
        Self {
            texture: element.background_image().texture.clone(),
            vertices
        }
    }
}

pub(crate) struct BasePipeline;

impl PipelineFactory for BasePipeline {
    type Primitive = Base;

    fn create(renderer: &mut Renderer, texture_format: TextureFormat, shader: &ShaderModule) -> RenderPipeline {

        let atlas = renderer.get_default_texture_atlas();

        let layout = renderer.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Base Pipeline Layout"),
            immediate_size: 0,
            bind_group_layouts: &[
                Some(&atlas.bind_group_layout)
            ],
        });

        let buffer_layout = Vertex::buffer_layout();

        let desc = RenderPipelineDescriptor {
            label: Some("Base Render Pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(buffer_layout)],
                compilation_options: wgpu::PipelineCompilationOptions::default()
            },

            fragment: Some(wgpu::FragmentState {
                module: shader,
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

        };

        renderer.create_pipeline(&desc)
    }
}