use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::sync::Arc;
use image::EncodableLayout;
use winit::window::{Window, WindowAttributes};
use crate::ImageHandle;
use crate::renderer::Renderer;

pub mod runtime;

pub trait ImageSource {
    fn data(self) -> anyhow::Result<image::DynamicImage>;
}

impl <const N:usize> ImageSource for &[u8; N] {
    fn data(self) -> anyhow::Result<image::DynamicImage> {
        Ok(image::load_from_memory(self)?)
    }
}


impl ImageSource for &str {
    fn data(self) -> anyhow::Result<image::DynamicImage> {
        Ok(image::open(self)?)
    }
}



pub struct App {
    pub(crate) window: Arc<Window>,
    pub(crate) renderer: Renderer,
    image_store: HashMap<String, ImageHandle>,
}

impl App {

    fn allocate_image(&mut self, image: image::DynamicImage) -> anyhow::Result<ImageHandle>{

        let rectangle = {
            let atlas = self.renderer.get_default_texture_atlas_mut();

            atlas.reserve_space(image.width(), image.height())
                .ok_or_else(|| anyhow::anyhow!("Could not put image in TextureAtlas"))?
        }.to_u32();

        let pos = rectangle.min;

        let atlas = self.renderer.get_default_texture_atlas();

        atlas.write_region(
            &self.renderer.queue,
            pos.x,
            pos.y,
            rectangle.width(),
            rectangle.height(),
            image.to_rgba8().as_bytes()
        );

        let uvs = atlas.get_region_uvs(
            pos.x,
            pos.y,
            rectangle.width(),
            rectangle.height()
        );

        Ok(ImageHandle {
            texture: String::from(Renderer::DEFAULT_TEXTURE_ATLAS_ID),
            width: image.width(),
            height: image.height(),
            uvs
        })
    }

    pub fn load_image(&mut self, id: impl Into<String>, source: impl ImageSource)  -> anyhow::Result<ImageHandle> {
        let id = id.into();

        if self.image_store.contains_key(&id) {
            return Ok(self.image_store.get(&id).unwrap().clone());
        }

        let image = source.data()?;
        let handle = self.allocate_image(image)?;

        self.image_store.insert(id, handle.clone());
        Ok(handle)
    }

    pub fn get_image(&self, id: impl Into<String>) -> Option<ImageHandle> {
        self.image_store.get(&id.into())
            .map(|h| h.clone())
    }
}