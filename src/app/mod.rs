use std::any::Any;
use std::fmt::Debug;
use crate::{Element, IntoElement, UITree};
use crate::layout::{layout, SizingConstraint, FixedConstraint, LengthConstraint};
use crate::renderer::Renderer;
use std::sync::Arc;
use wgpu::hal::DynCommandEncoder;
use winit::application::ApplicationHandler;
use winit::event::{KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::{Window, WindowId};
use crate::renderer::primitives::Primitive;

pub trait Message: Any {}

impl dyn Message {
    pub fn as_any(&self) -> &dyn Any { self }
}

pub trait View: Debug {
    fn update(&mut self, message: &dyn Message);
    fn view(&self) -> impl IntoElement;
}


#[derive(Debug)]
pub struct App<T> {
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    tree: UITree,
    view: T,
}

impl <T> App<T> where T: View
{
    pub fn new(view: T) -> Self {
        let mut tree = UITree::new();
        tree.root_mut().children = vec![Box::new(view.view().into_element())];
        Self {
            window: None,
            renderer: None,
            tree,
            view,
        }
    }

    pub fn run(mut self) -> anyhow::Result<()>
    {
        env_logger::init();
        let event_loop = EventLoop::with_user_event()
            .build()?;
        
        event_loop.run_app(&mut self)?;

        Ok(())
    }

    fn resize(&mut self, width: u32, height: u32) {
        if let Some(renderer) = &mut self.renderer {
            if width > 0 && height > 0 {
                renderer.is_surface_configured = false;
                let max_texture_size = renderer.device.limits().max_texture_dimension_2d;
                renderer.config.width = width.min(max_texture_size);
                renderer.config.height = height.min(max_texture_size);
                renderer.surface.configure(&renderer.device, &renderer.config);

                self.tree.root.layout_mut().sizing = SizingConstraint {
                    width: LengthConstraint::Fixed(FixedConstraint::Real(width as f32)),
                    height: LengthConstraint::Fixed(FixedConstraint::Real(height as f32))
                };

                layout(&mut self.tree);

                renderer.is_surface_configured = true;
            }
        }
    }

    fn update(&mut self) {
        // TODO: check for events in the tree (mouse, keyboard...)
        // Collect messages generated for those events

        let messages: Vec<&dyn Message> = vec![];

        for message in &messages {
            self.view.update(*message);
        }

        if !messages.is_empty() {
            self.tree.root_mut().children = vec![Box::new(self.view.view().into_element())];
            layout(&mut self.tree);
        }
    }


    fn render(&mut self) {
        if let Some(renderer) = &self.renderer && renderer.is_surface_configured {
            renderer.begin(|encoder, output| {
                renderer.begin_render_pass("Render Pass", output, encoder, |render_pass| {

                    let primitives = self.tree.root().primitives(renderer);
                    for primitive in primitives {
                        primitive.render(renderer, render_pass);
                    }
                });
            });
        }
    }
}

impl <T> ApplicationHandler for App<T> where T: View
{
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window_attributes = Window::default_attributes();

        let window = Arc::new(event_loop.create_window(window_attributes).unwrap());
        window.set_title("Rui App");

        let window_size = window.inner_size();
        self.tree.root_mut().layout.sizing = SizingConstraint {
            width: LengthConstraint::Fixed(FixedConstraint::Real(window_size.width as f32)),
            height: LengthConstraint::Fixed(FixedConstraint::Real(window_size.height as f32))
        };

        layout(&mut self.tree);

        self.renderer = Some(pollster::block_on(Renderer::new(window.clone())).unwrap());
        self.window = Some(window);
    }


    fn window_event(&mut self, event_loop: &ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => self.resize(size.width, size.height),
            WindowEvent::RedrawRequested if let Some(renderer) = &self.renderer && renderer.is_surface_configured=> {
                self.render();
                self.update();
            },
            WindowEvent::KeyboardInput {
                event: KeyEvent {
                    physical_key: PhysicalKey::Code(key_code),
                    state,
                    ..
                },
                ..
            } => {

            }
            _ => {}
        }
    }


}