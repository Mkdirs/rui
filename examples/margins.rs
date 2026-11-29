use rui::app::{run, Component, Message};
use rui::{container, UINode, widget, length};
use rui::layout::Align;

#[derive(Debug)]
struct Comp;

impl Component for Comp {
    fn update(&mut self, message: &dyn Message) {
        todo!()
    }

    fn view(&self) -> UINode {
        container()
            .width(length!(50%))
            .height(length!(100%))
            .color([0.5, 0.5, 0.5, 1.0])
            .column()
            .padding(10.0)
            .content(vec![
                widget()
                    .width(length!(100%))
                    .height(length!(100))
                    .color([1.0, 0.0, 0.0, 1.0])
                    .into(),

                widget()
                    .width(length!(100%))
                    .height(length!(100))
                    .color([0.0, 1.0, 0.0, 1.0])
                    .margin_top(5.0)
                    .margin_bottom(10.0)
                    .margin_left(10.0)
                    .margin_right(-10.0)
                    .into(),

                widget()
                    .width(length!(100%))
                    .height(length!(100))
                    .color([0.0, 0.0, 1.0, 1.0])
                    .into()
            ])
            .into()
    }
}

fn main() -> anyhow::Result<()> {
    run(Comp)
}