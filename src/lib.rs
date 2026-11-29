pub mod layout;
pub mod app;
mod renderer;

use crate::layout::{Axis, AxisAligned, Layout, FixedConstraint, Position, SizingConstraint, LengthConstraint, Padding, Align, Alignment, Margin};
use std::collections::VecDeque;
use std::fmt::Debug;

#[macro_export]
macro_rules! length {
    ($(min($($min:tt)*))? $(pref($($pref:tt)*))? $(max($($max:tt)*))?) => {$crate::layout::LengthConstraint::Flex {
        min: length!(@inner $($($min)*)?),
        preferred: length!(@inner $($($pref)*)?),
        max: length!(@inner $($($max)*)?),
    }};

    // (#FIT) => {crate::LengthConstraint::Fixed(length!(@inner))};
    ($real:literal %) => {$crate::layout::LengthConstraint::Fixed(length!(@inner $real %))};
    ($real:expr) => {$crate::layout::LengthConstraint::Fixed(length!(@inner $real))};
    () => {$crate::LengthConstraint::Fixed(length!(@inner))};

    // (@inner #FIT) => {crate::FixedConstraint::FitContent};
    (@inner $real:literal %) => {$crate::layout::FixedConstraint::RatioParent( $real as f32 / 100.0 )};
    (@inner $real:expr) => {$crate::layout::FixedConstraint::Real($real as f32)};
    (@inner) => {$crate::layout::FixedConstraint::FitContent};
}

pub trait Element{
    fn layout(&self) -> Layout;
    fn layout_mut(&mut self) -> &mut Layout;
    fn dimensions(&self) -> &Dimensions;
    fn dimensions_mut(&mut self) -> &mut Dimensions;

    fn position(&self) -> &Position;
    fn position_mut(&mut self) -> &mut Position;

    fn position_along(&self, axis: Axis) -> f32 {
        match axis {
            Axis::Horizontal => self.position().x,
            Axis::Vertical => self.position().y,
        }
    }

    fn position_along_mut(&mut self, axis: Axis) -> &mut f32 {
        match axis {
            Axis::Horizontal => &mut self.position_mut().x,
            Axis::Vertical => &mut self.position_mut().y,
        }
    }

    fn color(&self) ->[f32; 4];
    fn color_mut(&mut self) ->&mut [f32; 4];

    fn width(&self) -> f32 { self.dimensions().width }
    fn set_width(&mut self, w: f32) { self.dimensions_mut().width = w; }
    fn width_mut(&mut self) -> &mut f32 { &mut self.dimensions_mut().width }

    fn max_width(&self) -> f32 { self.dimensions().max_width }
    fn set_max_width(&mut self, w: f32) { self.dimensions_mut().max_width = w; }
    fn max_width_mut(&mut self) -> &mut f32 { &mut self.dimensions_mut().max_width }

    fn min_width(&self) -> f32 { self.dimensions().min_width }
    fn set_min_width(&mut self, w: f32) { self.dimensions_mut().min_width = w; }
    fn min_width_mut(&mut self) -> &mut f32 { &mut self.dimensions_mut().min_width }

    fn height(&self) -> f32 { self.dimensions().height }
    fn set_height(&mut self, h: f32) { self.dimensions_mut().height = h; }
    fn height_mut(&mut self) -> &mut f32 { &mut self.dimensions_mut().height }

    fn max_height(&self) -> f32 { self.dimensions().max_height }
    fn set_max_height(&mut self, h: f32) { self.dimensions_mut().max_height = h; }
    fn max_height_mut(&mut self) -> &mut f32 { &mut self.dimensions_mut().max_height }

    fn min_height(&self) -> f32 { self.dimensions().min_height }
    fn set_min_height(&mut self, h: f32) { self.dimensions_mut().min_height = h; }
    fn min_height_mut(&mut self) -> &mut f32 { &mut self.dimensions_mut().min_height }

    fn length_along(&self, axis: Axis) -> f32 {
        match axis {
            Axis::Horizontal => self.width(),
            Axis::Vertical => self.height(),
        }
    }

    fn length_along_mut(&mut self, axis: Axis) -> &mut f32 {
        match axis {
            Axis::Horizontal => self.width_mut(),
            Axis::Vertical => self.height_mut(),
        }
    }

    fn max_length_along(&self, axis: Axis) -> f32 {
        match axis {
            Axis::Horizontal => self.max_width(),
            Axis::Vertical => self.max_height(),
        }
    }

    fn max_length_along_mut(&mut self, axis: Axis) -> &mut f32 {
        match axis {
            Axis::Horizontal => self.max_width_mut(),
            Axis::Vertical => self.max_height_mut(),
        }
    }

    fn min_length_along(&self, axis: Axis) -> f32 {
        match axis {
            Axis::Horizontal => self.min_width(),
            Axis::Vertical => self.min_height(),
        }
    }

    fn min_length_along_mut(&mut self, axis: Axis) -> &mut f32 {
        match axis {
            Axis::Horizontal => self.min_width_mut(),
            Axis::Vertical => self.min_height_mut(),
        }
    }
    
    fn additional_length(&self, axis: Axis) -> f32 {
        let (start, end) = self.layout().padding.along(axis);
        start + end
    }
    
    fn flows_along(&self, axis: Axis) -> bool {
        self.layout().direction == axis
    }
}

pub struct ElementBuilder<T> {
    element: T,
}

impl <T> ElementBuilder<T> where T: Element {
    pub fn width(mut self, w: LengthConstraint) -> Self {
        self.element.layout_mut().sizing.width = w;
        self
    }

    pub fn height(mut self, h: LengthConstraint) -> Self {
        self.element.layout_mut().sizing.height = h;
        self
    }

    pub fn fill(self) -> Self {
        self.width(length!(100%)).height(length!(100%))
    }

    pub fn padding(mut self, padding: f32) -> Self {
        self.element.layout_mut().padding = Padding {
            top: padding,
            bottom: padding,
            left: padding,
            right: padding,
        };
        self
    }

    pub fn padding_top(mut self, padding: f32) -> Self {
        self.element.layout_mut().padding.top = padding;
        self
    }

    pub fn padding_bottom(mut self, padding: f32) -> Self {
        self.element.layout_mut().padding.bottom = padding;
        self
    }

    pub fn padding_left(mut self, padding: f32) -> Self {
        self.element.layout_mut().padding.left = padding;
        self
    }

    pub fn padding_right(mut self, padding: f32) -> Self {
        self.element.layout_mut().padding.right = padding;
        self
    }

    pub fn padding_horizontal(self, padding: f32) -> Self {
        self.padding_left(padding).padding_right(padding)
    }

    pub fn padding_vertical(self, padding: f32) -> Self {
        self.padding_top(padding).padding_bottom(padding)
    }
    
    pub fn margin(mut self, margin: f32) -> Self {
        self.element.layout_mut().margin = Margin {
            top: margin,
            bottom: margin,
            left: margin,
            right: margin,
        };
        
        self
    }
    
    pub fn margin_top(mut self, margin: f32) -> Self {
        self.element.layout_mut().margin.top = margin;
        self
    }

    pub fn margin_bottom(mut self, margin: f32) -> Self {
        self.element.layout_mut().margin.bottom = margin;
        self
    }

    pub fn margin_left(mut self, margin: f32) -> Self {
        self.element.layout_mut().margin.left = margin;
        self
    }

    pub fn margin_right(mut self, margin: f32) -> Self {
        self.element.layout_mut().margin.right = margin;
        self
    }

    pub fn margin_horizontal(self, margin: f32) -> Self {
        self.margin_left(margin).margin_right(margin)
    }
    pub fn margin_vertical(self, margin: f32) -> Self {
        self.margin_top(margin).margin_bottom(margin)
    }

    pub fn horizontal_alignment(mut self, align: Align) -> Self {
        self.element.layout_mut().alignment.horizontal = align;
        self
    }

    pub fn vertical_alignment(mut self, align: Align) -> Self {
        self.element.layout_mut().alignment.vertical = align;
        self
    }

    pub fn center(mut self) -> Self {
        self.element.layout_mut().alignment = Alignment {
            horizontal: Align::Center,
            vertical: Align::Center,
        };

        self
    }

    pub fn row(mut self) -> Self {
        self.element.layout_mut().direction = Axis::Horizontal;
        self
    }

    pub fn column(mut self) -> Self {
        self.element.layout_mut().direction = Axis::Vertical;
        self
    }

    pub fn color(mut self, color: [f32;4]) -> Self {
        *self.element.color_mut() = color;
        self
    }
}

impl ElementBuilder<Container> {
    pub fn gap(mut self, gap: f32) -> Self {
        self.element.child_gap = gap;
        self
    }

    pub fn content(mut self, content: Vec<UINode>) -> Self {
        self.element.children = content;
        self
    }

    pub fn child(mut self, child: impl Into<UINode>) -> Self {
        self.element.add(child);
        self
    }
}

impl <T> Into<UINode>  for ElementBuilder<T> where T: Into<UINode> {
    fn into(self) -> UINode {
        self.element.into()
    }
}

pub fn container() -> ElementBuilder<Container> {
    ElementBuilder {
        element: Container::new(),
    }
}

pub fn widget() -> ElementBuilder<Widget> {
    ElementBuilder {
        element: Widget::new(),
    }
}


#[derive(Debug, Clone)]
pub enum UINode {
    Widget(Widget),
    Container(Container)
}

impl Element for UINode {
    fn layout(&self) -> Layout {
        match self {
            UINode::Widget(w) => w.layout(),
            UINode::Container(c) => c.layout()
        }
    }

    fn layout_mut(&mut self) -> &mut Layout {
        match self {
            UINode::Widget(w) => w.layout_mut(),
            UINode::Container(c) => c.layout_mut()
        }
    }


    fn dimensions(&self) -> &Dimensions {
        match self {
            UINode::Widget(w) => w.dimensions(),
            UINode::Container(c) => c.dimensions()
        }
    }

    fn dimensions_mut(&mut self) -> &mut Dimensions {
        match self {
            UINode::Widget(w) => w.dimensions_mut(),
            UINode::Container(c) => c.dimensions_mut()
        }
    }

    fn position(&self) -> &Position {
        match self {
            UINode::Widget(w) => w.position(),
            UINode::Container(c) => c.position()
        }
    }

    fn position_mut(&mut self) -> &mut Position {
        match self {
            UINode::Widget(w) => w.position_mut(),
            UINode::Container(c) => c.position_mut()
        }
    }

    fn color(&self) -> [f32; 4] {
        match self {
            UINode::Widget(w) => w.color(),
            UINode::Container(c) => c.color()
        }
    }

    fn color_mut(&mut self) -> &mut [f32; 4] {
        match self {
            UINode::Widget(w) => w.color_mut(),
            UINode::Container(c) => c.color_mut()
        }
    }
}


#[derive(Debug, Default, Clone, Copy)]
pub struct Dimensions {
    width: f32,
    height: f32,
    max_width: f32,
    max_height: f32,
    min_width: f32,
    min_height: f32,
}

impl From<(f32, f32)> for Dimensions {
    fn from((w, h): (f32, f32)) -> Self {
        Self {
            width: w,
            height: h,
            max_width: w,
            max_height: h,
            min_width: w,
            min_height: h,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Widget {
    layout: Layout,
    dimensions: Dimensions,
    position: Position,
    color: [f32; 4],
}

impl Widget {
    pub(crate) fn new() -> Self {
        Self {
            layout: Default::default(),
            dimensions: Default::default(),
            position: Default::default(),
            color: [0.0, 0.0, 0.0, 0.0],
        }
    }
}

impl Element for Widget {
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

    fn color(&self) -> [f32; 4] { self.color }

    fn color_mut(&mut self) -> &mut [f32; 4] { &mut self.color }
}


#[derive(Debug, Clone)]
pub struct Container {
    layout: Layout,
    dimensions: Dimensions,
    position: Position,
    color: [f32; 4],
    pub child_gap: f32,
    children: Vec<UINode>,
}


impl Element for Container {
    fn layout(&self) -> layout::Layout {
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

    fn color(&self) -> [f32; 4] { self.color }
    fn color_mut(&mut self) -> &mut [f32; 4] { &mut self.color }
}


impl Container {
    pub(crate) fn new() -> Self {
        Self {
            layout: Default::default(),
            dimensions: Default::default(),
            position: Default::default(),
            color: Default::default(),
            child_gap: 0.0,
            children: Vec::new(),
        }
    }

    pub(crate) fn add(&mut self, child: impl Into<UINode>) {
        self.children.push(child.into());
    }

    pub(crate) fn children(&self) -> Vec<&UINode> {
        self.children.iter()
            .collect()
    }

    pub(crate) fn children_mut(&mut self) -> Vec<&mut UINode> {
        self.children.iter_mut()
            .collect()
    }


    pub(crate) fn traverse_children<T: Copy>(&self, initial_value: T, mut cb: impl FnMut(T, &Container, &UINode) -> T) {
        let mut stack = VecDeque::new();
        stack.push_back(self);
        let mut acc = initial_value;
        
        while let Some(container) = stack.pop_front() {
            for child in container.children() {
                acc = cb(acc, container, child);
                match child {
                    UINode::Container(c) => stack.push_back(c),
                    _ => {}
                }
            }
            acc = initial_value;
        }
    }

    pub(crate) fn traverse_children_mut<T: Copy>(&mut self, initial_value: T, mut cb: impl FnMut(T, &Container, &mut UINode) -> T) {
        let mut stack = VecDeque::new();
        stack.push_back(self);
        let mut acc = initial_value;

        while let Some(container) = stack.pop_front() {
            let clone = container.clone();
            for child in container.children_mut() {
                acc = cb(acc, &clone, child);
                match child {
                    UINode::Container(c) => stack.push_back(c),
                    _ => {}
                }
            }
            acc = initial_value;
        }
    }
}

impl Into<UINode> for Widget {
    fn into(self) -> UINode { UINode::Widget(self) }
}

impl Into<UINode> for Container {
    fn into(self) -> UINode { UINode::Container(self) }
}


#[derive(Debug, Clone)]
pub struct UITree{
    root: UINode,
}

impl UITree {
    pub fn new() -> Self {
        Self {
            root: Container::new().into(),
        }
    }
    
    pub fn with_dimensions(width: f32, height: f32) -> Self {
        Self {
            root: Container {
                layout: Layout {
                    sizing: SizingConstraint {
                        width: LengthConstraint::Fixed(FixedConstraint::Real(width)),
                        height: LengthConstraint::Fixed(FixedConstraint::Real(height)),
                    },
                    ..Default::default()
                },
                ..Container::new()
            }.into(),
        }
    }

    pub fn add(&mut self, node: impl Into<UINode>) {
        self.root_mut().add(node.into());
    }

    pub fn root(&self) -> &Container {
        match &self.root {
            UINode::Container(c) => c,
            _ => panic!("Expected a container in tree root"),
        }
    }

    pub fn root_mut(&mut self) -> &mut Container {
        match &mut self.root {
            UINode::Container(c) => c,
            _ => panic!("Expected a container in tree root"),
        }
    }
}