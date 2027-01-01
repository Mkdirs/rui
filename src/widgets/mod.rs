use std::fmt::Debug;
use std::marker::PhantomData;
use crate::{Dimensions, Element, ElementBuilder, FromElement, ImageHandle};
use crate::layout::{Layout, Position};
use crate::renderer::primitives::Primitive;
use crate::renderer::Renderer;

#[derive(Debug, Clone)]
pub struct Widget<T> {
    pub(crate) layout: Layout,
    pub(crate)dimensions: Dimensions,
    pub(crate)position: Position,
    pub(crate)color: [f32; 4],
    pub(crate) background_image: ImageHandle,
    primitive: T
}

impl <T> Widget<T> where T: Primitive + FromElement + Default {
    pub(crate) fn new() -> Self {
        Self {
            layout: Default::default(),
            dimensions: Default::default(),
            position: Default::default(),
            color: [1.0; 4],
            background_image: Default::default(),
            primitive: T::default(),
        }
    }
}

impl <T> Element for Widget<T> where T: Primitive + FromElement + 'static {
    fn layout(&self) -> Layout {
        self.layout
    }

    fn layout_mut(&mut self) -> &mut Layout {
        &mut self.layout
    }


    fn dimensions(&self) -> &Dimensions {
        &self.dimensions
    }

    fn dimensions_mut(&mut self) -> &mut Dimensions {
        &mut self.dimensions
    }

    fn position(&self) -> &Position { &self.position }
    fn position_mut(&mut self) -> &mut Position { &mut self.position }

    fn primitives(&self, renderer: &Renderer) -> Vec<Box<dyn Primitive>> {
        vec![Box::new(T::from_element(self, renderer))]
    }
    
    fn color(&self) -> [f32; 4] { self.color }

    fn color_mut(&mut self) -> &mut [f32; 4] { &mut self.color }

    fn background_image(&self) -> &ImageHandle {
        &self.background_image
    }

    fn background_image_mut(&mut self) -> &mut ImageHandle {
        &mut self.background_image
    }
}

pub fn widget<T>() -> ElementBuilder<Widget<T>> where T: Primitive + FromElement + Default {
    ElementBuilder {
        element: Widget::new(),
    }
}