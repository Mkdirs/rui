
pub struct Texture {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub bind_group_layout: wgpu::BindGroupLayout,
    pub bind_group: wgpu::BindGroup,
    pub sampler: wgpu::Sampler,
    allocator: guillotiere::SimpleAtlasAllocator
}


#[derive(Debug, Default, Copy, Clone, PartialEq)]
pub struct TextureUVs {
    pub u_min: f32,
    pub u_max: f32,
    pub v_min: f32,
    pub v_max: f32,
}

impl Texture {
    pub fn new(device: &wgpu::Device, label: &str, width: u32, height: u32) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[]
        });

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });

        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(&format!("{} Bind Group Layout", label)),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None
                },

                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None
                }
            ]
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },

                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                }
            ],
            label: Some(&format!("{} Bind Group", label)),
        });

        Self {
            texture,
            view,
            sampler,
            bind_group_layout: layout,
            bind_group,
            allocator: guillotiere::SimpleAtlasAllocator::new(guillotiere::size2(width as i32, height as i32)),
        }
    }

    pub fn write(&self, queue: &wgpu::Queue, data: &[u8]) {
        self.write_region(queue, 0, 0, self.texture.width(), self.texture.height(), data);
    }

    pub fn write_region(&self, queue: &wgpu::Queue, x: u32, y: u32, width: u32, height: u32, data: &[u8]) {
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1
        };

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x,
                    y,
                    z: 0
                },
                aspect: wgpu::TextureAspect::All
            },
            data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * width),
                rows_per_image: Some(height)
            },
            size
        );
    }

    pub fn get_region_uvs(&self, x: u32, y: u32, width: u32, height: u32) -> TextureUVs {
        TextureUVs {
            u_min: (x as f32) / self.texture.width() as f32,
            u_max: (x + width) as f32 / self.texture.width() as f32,
            v_min: (y as f32) / self.texture.height() as f32,
            v_max: (y + height) as f32 / self.texture.height() as f32,
        }
    }
    
    pub fn reserve_space(&mut self, width: u32, height: u32) -> Option<guillotiere::Rectangle>{
        self.allocator.allocate(guillotiere::size2(width as i32, height as i32))
    }

    // pub fn allocate(&mut self, queue: &wgpu::Queue, width: u32, height: u32, data: &[u8]) -> Option<TextureUVs>{
    //     let foo = self.allocator.allocate(guillotiere::size2(width as i32, height as i32))?
    //         .to_u32();
    //     let pos = foo.min;
    // 
    //     self.write_region(queue, pos.x, pos.y, width, height, data);
    // 
    //     Some(self.get_region_uvs(pos.x, pos.y, width, height))
    // }
}