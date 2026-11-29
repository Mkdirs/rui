use rui::{UINode, container, length, widget};
use rui::app::{run, Component, Message};
use rui::layout::Align;

#[derive(Debug, Default)]
struct MyComp;

impl Component for MyComp {
    fn update(&mut self, message: &dyn Message) {
        todo!()
    }

    fn view(&self) -> UINode {
        container()
            .width(length!(100%))
            .height(length!(50%))
            .color([1.0, 0.0, 0.0, 1.0])
            .padding(10.0)
            .gap(10.0)
            .vertical_alignment(Align::Center)
            .content(vec![
                // White square
                widget()
                    .width(length!( 100))
                    .height(length!(50%))
                    .color([1.0, 1.0, 1.0, 1.0])
                    .margin_left(20.0)
                    .into(),

                // Black square
                widget()
                    .width(length!(max(100%)))
                    .height(length!(min(100) max(100%)))
                    .color([0.0, 0.0, 0.0, 1.0]).into(),

                // Blue square
                widget()
                    .width(length!(100))
                    .height(length!(100))
                    .color([0.0, 0.0, 1.0, 1.0]).into()
            ])
            .into()
    }
}

fn main() -> anyhow::Result<()> {
    let comp = MyComp::default();
    run(comp)
}