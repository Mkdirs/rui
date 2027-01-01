use rui::app::{App};
use rui::{container, length, IntoElement, ImageHandle};
use rui::app::runtime::{Message, Runtime, View};
use rui::renderer::primitives::base::Base;
use rui::widgets::widget;

#[derive(Debug, Default)]
struct Comp;


impl View for Comp {
    fn update(&mut self, app: &mut App, message: &dyn Message) {
        todo!()
    }

    fn view(&self, app: &App) -> impl IntoElement {
        container()
            .width(length!(50%))
            .height(length!(100%))
            .color([0.5, 0.5, 0.5, 1.0])
            .column()
            .padding(10.0)
            .content(vec![
                widget::<Base>()
                    .width(length!(100%))
                    .height(length!(100))
                    .color([1.0, 0.0, 0.0, 1.0]),

                widget::<Base>()
                    .width(length!(100%))
                    .height(length!(100))
                    .color([0.0, 1.0, 0.0, 1.0])
                    .margin_top(5.0)
                    .margin_bottom(10.0)
                    .margin_left(10.0)
                    .margin_right(-10.0),

                widget::<Base>()
                    .width(length!(100%))
                    .height(length!(100))
                    .color([0.0, 0.0, 1.0, 1.0])
            ])
    }
}

fn main() -> anyhow::Result<()> {
    Runtime::new(Comp::default())
        .run()
}