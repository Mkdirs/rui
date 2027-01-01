use std::any::Any;
use std::fmt::Debug;
use std::rc::Rc;
use crate::{Element, IntoElement, UITree};
use crate::layout::{layout, SizingConstraint, FixedConstraint, LengthConstraint};
use crate::renderer::Renderer;
use std::sync::Arc;
use wgpu::hal::DynCommandEncoder;
use wgpu::ShaderSource;
use winit::application::ApplicationHandler;
use winit::event::{KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::{Window, WindowAttributes, WindowId};
use crate::app::App;
use crate::renderer::primitives::base::BasePipeline;
use crate::renderer::primitives::Primitive;
use crate::renderer::texture::Texture;

pub trait Message: Any {}

impl dyn Message {
    pub fn as_any(&self) -> &dyn Any { self }
}

pub struct InitMessage;
impl Message for InitMessage {}


pub trait View: Debug {
    fn init(&mut self, app: &mut App) {}
    fn update(&mut self, app: &mut App, message: &dyn Message);
    fn view(&self, app: &App) -> impl IntoElement;
}


// #[derive(Debug)]
pub struct Runtime<V> {
    tree: UITree,
    view: V,
    app: Option<App>,
    window_attributes: WindowAttributes,
    app_options_cb: Box<dyn Fn(&mut App)>,
}


impl <T> Runtime<T> where T: View
{
    pub fn new(view: T) -> Self {
        Self {
            tree: UITree::new(),
            view,
            app: None,
            window_attributes: WindowAttributes::default(),
            app_options_cb: Box::new(|_| {}),
        }
    }
    
    pub fn with_window_attributes(mut self, window_attributes: WindowAttributes) -> Self {
        self.window_attributes = window_attributes;
        self
    }
    pub fn with_app<F>(mut self, cb: F) -> Self  where F: Fn(&mut App) + 'static {
        self.app_options_cb = Box::new(cb);
        self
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
        if let Some(app) = &mut self.app {
            if width > 0 && height > 0 {
                app.renderer.is_surface_configured = false;
                let max_texture_size = app.renderer.device.limits().max_texture_dimension_2d;
                app.renderer.config.width = width.min(max_texture_size);
                app.renderer.config.height = height.min(max_texture_size);
                app.renderer.surface.configure(&app.renderer.device, &app.renderer.config);

                self.tree.root.layout_mut().sizing = SizingConstraint {
                    width: LengthConstraint::Fixed(FixedConstraint::Real(width as f32)),
                    height: LengthConstraint::Fixed(FixedConstraint::Real(height as f32))
                };

                layout(&mut self.tree);

                app.renderer.is_surface_configured = true;
            }
        }
    }

    fn update(&mut self) {
        // TODO: check for events in the tree (mouse, keyboard...)
        // Collect messages generated for those events

        let messages: Vec<&dyn Message> = vec![];

        for message in &messages {
            self.view.update(self.app.as_mut().unwrap(), *message);
        }

        if !messages.is_empty() {
            self.tree.root_mut().children = vec![Box::new(self.view.view(self.app.as_ref().unwrap()).into_element())];
            layout(&mut self.tree);
        }
    }


    fn render(&mut self) {
        if let Some(app) = &self.app && app.renderer.is_surface_configured {
            app.renderer.begin(|encoder, output| {
                app.renderer.begin_render_pass("Render Pass", output, encoder, |render_pass| {

                    let primitives = self.tree.root().primitives(&app.renderer);
                    for primitive in primitives {
                        primitive.render(&app.renderer, render_pass);
                    }
                });
            });
        }
    }
}

impl <T> ApplicationHandler for Runtime<T> where T: View
{
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.app.is_some() {
            return;
        }
        
        let mut app = {
            let window = Arc::new(event_loop.create_window(self.window_attributes.clone()).unwrap());

            let mut renderer = pollster::block_on(Renderer::new(window.clone())).unwrap();

            App {
                window,
                renderer,
                image_store: Default::default(),
            }
        };

        (self.app_options_cb)(&mut app);

        self.view.init(&mut app);

        let window_size = app.window.inner_size();
        self.tree.root_mut().children = vec![Box::new(self.view.view(&app).into_element())];
        self.tree.root_mut().layout.sizing = SizingConstraint {
            width: LengthConstraint::Fixed(FixedConstraint::Real(window_size.width as f32)),
            height: LengthConstraint::Fixed(FixedConstraint::Real(window_size.height as f32))
        };

        layout(&mut self.tree);
        
        self.app = Some(app);
    }


    fn window_event(&mut self, event_loop: &ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => self.resize(size.width, size.height),
            WindowEvent::RedrawRequested if let Some(app) = &self.app && app.renderer.is_surface_configured=> {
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