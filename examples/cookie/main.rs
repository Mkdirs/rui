use winit::window::WindowAttributes;
use rui::app::App;
use rui::app::runtime::{Message, Runtime, View};
use rui::{container, IntoElement, length};
use rui::renderer::primitives::base::Base;
use rui::widgets::widget;

#[derive(Debug)]
pub struct CookieClicker;

impl View for CookieClicker {
    fn init(&mut self, app: &mut App) {
        app.load_image("cookie", include_bytes!("cookie.png"))
            .expect("Failed to load cookie file");
    }

    fn update(&mut self, app: &mut App, message: &dyn Message) {

    }

    fn view(&self, app: &App) -> impl IntoElement {
        let img = app.get_image("cookie")
            .unwrap();

        container()
            .width(length!(100%))
            .height(length!(100%))
            .center()
            .child(
                widget::<Base>()
                    .width(length!(25%))
                    .height(length!(25%))
                    .image(img)
            )
    }
}

fn main() -> anyhow::Result<()> {
    Runtime::new(CookieClicker)
        .with_window_attributes(
            WindowAttributes::default()
                .with_title("Cookie Clicker")
        )
        .run()
}