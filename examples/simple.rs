use rui::{container, length, IntoElement};
use rui::app::{View, Message, App};
use rui::layout::Align;
use rui::renderer::primitives::base::Base;
use rui::widgets::widget;

#[derive(Debug, Default)]
struct MyComp;

impl View for MyComp {
    fn update(&mut self, message: &dyn Message) {
        todo!()
    }

    fn view(&self) -> impl IntoElement {
        container()
            .width(length!(100%))
            .height(length!(50%))
            .color([1.0, 0.0, 0.0, 1.0])
            .padding(10.0)
            .gap(10.0)
            .vertical_alignment(Align::Center)
            .content(vec![
                // White square
                widget::<Base>()
                    .width(length!( 100))
                    .height(length!(50%))
                    .color([1.0, 1.0, 1.0, 1.0])
                    .margin_left(20.0),

                // Black square
                widget::<Base>()
                    .width(length!(max(100%)))
                    .height(length!(min(100) max(100%)))
                    .color([0.0, 0.0, 0.0, 1.0]),

                // Blue square
                widget::<Base>()
                    .width(length!(100))
                    .height(length!(100))
                    .color([0.0, 0.0, 1.0, 1.0])
            ])
    }
}

fn main() -> anyhow::Result<()> {
    let comp = MyComp::default();
    App::new(comp)
        .run()
}