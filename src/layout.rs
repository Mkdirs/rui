use std::any::Any;
use std::rc::Rc;
use crate::{Container, Element, UITree};

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Layout {
    pub sizing: SizingConstraint,
    pub direction: Axis,
    pub alignment: Alignment,
    pub padding: Padding,
    pub margin: Margin,
}

impl Layout {
    pub fn flows_along(&self, axis: Axis) -> bool {
        self.direction == axis
    }
}


#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum Axis {
    #[default]
    Horizontal,
    Vertical
}

impl Axis {
    pub fn across(&self) -> Self {
        match self {
            Axis::Horizontal => Axis::Vertical,
            Axis::Vertical => Axis::Horizontal,
        }
    }
}

pub trait AxisAligned {
    type T;

    fn horizontal(&self) -> Self::T;
    fn vertical(&self) -> Self::T;
    fn along(&self, axis: Axis) -> Self::T {
        match axis {
            Axis::Horizontal => self.horizontal(),
            Axis::Vertical => self.vertical(),
        }
    }
}

#[derive(Debug, Default, PartialEq, Clone, Copy)]
pub enum Align {
    #[default]
    Start,
    Center,
    End
}

#[derive(Debug, Default, PartialEq, Clone, Copy)]
pub struct Alignment {
    pub horizontal: Align,
    pub vertical: Align,
}

impl AxisAligned for Alignment {
    type T = Align;
    fn horizontal(&self) -> Align {
        self.horizontal
    }
    fn vertical(&self) -> Align {
        self.vertical
    }
}


#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct SizingConstraint {
    pub width: LengthConstraint,
    pub height: LengthConstraint
}

impl AxisAligned for SizingConstraint {
    type T = LengthConstraint;

    fn horizontal(&self) -> Self::T {
        self.width
    }

    fn vertical(&self) -> Self::T {
        self.height
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LengthConstraint {
    Fixed(FixedConstraint),
    Flex {
        preferred: FixedConstraint,
        min: FixedConstraint,
        max: FixedConstraint
    }
}

impl Default for LengthConstraint {
    fn default() -> Self {
        LengthConstraint::Fixed(Default::default())
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum FixedConstraint {
    Real(f32),
    RatioParent(f32),
    #[default]
    FitContent
}


#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Padding {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

impl AxisAligned for Padding {
    type T = (f32, f32);

    fn horizontal(&self) -> Self::T {
        (self.left, self.right)
    }

    fn vertical(&self) -> Self::T {
        (self.top, self.bottom)
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Margin {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

impl AxisAligned for Margin {
    type T = (f32, f32);

    fn horizontal(&self) -> Self::T {
        (self.left, self.right)
    }

    fn vertical(&self) -> Self::T {
        (self.top, self.bottom)
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

impl AxisAligned for Position {
    type T = f32;

    fn horizontal(&self) -> Self::T { self.x }

    fn vertical(&self) -> Self::T { self.y }
}

pub fn layout(tree: &mut UITree){
    // Sizing
    apply_first_sizing_pass(0f32, &mut tree.root, Axis::Horizontal);
    flex_constraint_children_length(tree.root_mut(), Axis::Horizontal);

    // TODO: wrap text

    apply_first_sizing_pass(0f32, &mut tree.root, Axis::Vertical);
    flex_constraint_children_length(tree.root_mut(), Axis::Vertical);

    // Positioning
    position(tree.root_mut());
}


fn apply_first_sizing_pass(parent_inner_length: f32, node: &mut dyn Element, axis: Axis) {
    apply_length(parent_inner_length, node, axis);

    if let Some(container) = (node as &mut dyn Any).downcast_mut::<Container>() {
        // set children size first
        let container_inner_length = container.length_along(axis) - container.additional_length(axis);
        for child in container.children_mut() {
            apply_first_sizing_pass(container_inner_length, child, axis);
        }

        apply_length(parent_inner_length, node, axis);
    }
}

fn calculate_length(parent_inner_length: f32, node: &dyn Element, constraint: FixedConstraint, axis: Axis) -> f32 {
    match constraint {
        FixedConstraint::Real(length) => length.max(0f32) + node.additional_length(axis),

        FixedConstraint::FitContent if let Some(container) = (node as &dyn Any).downcast_ref::<Container>() =>
            fit_length(container, axis),

        FixedConstraint::FitContent => node.additional_length(axis),

        FixedConstraint::RatioParent(ratio_parent) =>
            parent_inner_length * ratio_parent.clamp(0f32, 1f32) + node.additional_length(axis)
    }
}

fn apply_length(parent_inner_length: f32, node: &mut dyn Element, axis: Axis) {
    match node.layout().sizing.along(axis) {
        LengthConstraint::Fixed(fixed) => {
            let length = calculate_length(parent_inner_length, node, fixed, axis);

            *node.length_along_mut(axis) = length;
            *node.min_length_along_mut(axis) = length;
            *node.max_length_along_mut(axis) = length;
        },
        LengthConstraint::Flex { preferred, min, max } => {
            let (min, mut max) = (
                calculate_length(parent_inner_length, node, min, axis),
                calculate_length(parent_inner_length, node, max, axis)
            );
            
            if max < min {
                max = min;
            }
            
            *node.min_length_along_mut(axis) = min;
            *node.max_length_along_mut(axis) = max;

            *node.length_along_mut(axis) = calculate_length(parent_inner_length, node, preferred, axis)
                .clamp(min, max);
        }
    }
}

fn flex_constraint_children_length(parent: &mut Container, axis: Axis) {
    flex_constraint_grow_children_length(parent, axis);
    flex_constraint_shrink_children_length(parent, axis);

    for child in parent.children_mut() {
        if let Some(container) = (child as &mut dyn Any).downcast_mut::<Container>() {
            flex_constraint_children_length(container, axis);
        }
    }
}

fn flex_constraint_grow_children_length(parent: &mut Container, axis: Axis) {
    let mut available_length = available_length(parent, axis);

    if parent.flows_along(axis) {
        let mut added_length = 0f32;

        while available_length > 0f32 {
            let growable = parent.children_mut().into_iter()
                .filter(|child|
                    child.length_along(axis) < child.max_length_along(axis)
                )
                .collect::<Vec<_>>();

            let count_growable = growable.len();

            if count_growable == 0 {
                break;
            }

            added_length = 0f32;
            for child in growable {
                let mut length_to_add = available_length / count_growable as f32;

                *child.length_along_mut(axis) += length_to_add;

                let overshoot = child.length_along(axis) - child.max_length_along(axis);

                if overshoot > 0f32 {
                    length_to_add -= overshoot;
                    *child.length_along_mut(axis) = child.max_length_along(axis);
                }

                added_length += length_to_add;
            }

            available_length -= added_length;
        }

    } else {
        let growable = parent.children_mut().into_iter()
            .filter(|child|
                child.length_along(axis) < child.max_length_along(axis)
            )
            .collect::<Vec<_>>();

        if growable.is_empty() {
            return;
        }

        for child in growable {
            let remaining_length = available_length - child.length_along(axis);

            if remaining_length > 0f32 {
                *child.length_along_mut(axis) = (child.length_along(axis) + remaining_length)
                    .min(child.max_length_along(axis));
            }
        }
    }
    


}

fn flex_constraint_shrink_children_length(parent: &mut Container, axis: Axis) {
    let mut available_length = available_length(parent, axis);

    if parent.flows_along(axis) {
        let mut removed_length = 0f32;

        while available_length < 0f32 {
            let shrinkable = parent.children_mut().into_iter()
                .filter(|child|
                    child.length_along(axis) > child.min_length_along(axis)
                )
                .collect::<Vec<_>>();

            let count_shrinkable = shrinkable.len();

            if count_shrinkable == 0 {
                break;
            }

            removed_length = 0f32;
            for child in shrinkable {
                let mut length_to_remove = available_length.abs() / count_shrinkable as f32;

                *child.length_along_mut(axis) -= length_to_remove;

                let overshoot = child.length_along(axis) - child.min_length_along(axis);

                if overshoot < 0f32 {
                    length_to_remove += overshoot.abs();
                    *child.length_along_mut(axis) = child.min_length_along(axis);
                }

                removed_length += length_to_remove;
            }

            available_length += removed_length;
        }

    } else {
        let shrinkable = parent.children_mut().into_iter()
            .filter(|child|
                child.length_along(axis) > child.min_length_along(axis)
            )
            .collect::<Vec<_>>();

        if shrinkable.is_empty() {
            return;
        }

        for child in shrinkable {
            let exceeded_length = child.length_along(axis) - available_length;

            if exceeded_length > 0f32 {
                *child.length_along_mut(axis) = (child.length_along(axis) - exceeded_length)
                    .max(child.min_length_along(axis));
            }
        }
    }
}

fn position(parent: &mut Container) {

    struct ParentCtx {
        layout: Layout,
        position: Position,
        child_gap: f32,
        available_length_h: f32,
        available_length_v: f32
    }

    parent.breadth_first_traversal_mut(
        |parent| {
            ParentCtx {
                layout: parent.layout,
                position: parent.position,
                child_gap: parent.child_gap,
                available_length_h: available_length(parent, Axis::Horizontal),
                available_length_v: available_length(parent, Axis::Vertical)
            }
        },
        0f32,
        |accumulated_child_offset, parent, child| {
            let parent_direction = parent.layout.direction;
            let origin = parent.position;
            let (margin_start_along_flow, margin_end_along_flow) = child.layout().margin
                .along(parent_direction);
            let (margin_start_across_flow, margin_end_across_flow) = child.layout().margin
                .along(parent_direction.across());

            // when margin is along the parent container
            // it only offset the child position
            *child.position_along_mut(parent_direction) = origin.along(parent_direction)
                + accumulated_child_offset
                + margin_start_along_flow;

            // when margin is not along the parent container
            // it changes the child length
            // margin ignore the element's min length
            *child.length_along_mut(parent_direction.across()) -= margin_start_across_flow + margin_end_across_flow;

            *child.position_along_mut(parent_direction.across()) =
                origin.along(parent_direction.across()) + margin_start_across_flow;

            for axis in [Axis::Horizontal, Axis::Vertical] {
                let available_length = match axis {
                    Axis::Horizontal => parent.available_length_h,
                    Axis::Vertical => parent.available_length_v
                } - if parent.layout.flows_along(axis) {
                    0.0
                } else { child.length_along(axis) };

                let (padding_start, _) = parent.layout.padding.along(axis);

                *child.position_along_mut(axis) += match parent.layout.alignment.along(axis) {
                    Align::Start => padding_start,
                    Align::Center =>  padding_start + (available_length / 2.0) ,
                    Align::End => padding_start + available_length,
                };
            }

            accumulated_child_offset + child.length_along(parent_direction)
                + parent.child_gap
                + margin_start_along_flow
                + margin_end_along_flow
        }
    );
}

fn available_length(parent: &Container, axis: Axis) -> f32 {
    parent.length_along(axis) - parent.additional_length(axis) - if parent.flows_along(axis) {
        length_used_by_children(parent)
    } else { 0f32 }

}

fn length_used_by_children(parent: &Container) -> f32 {
    parent.children().iter()
        .fold(0f32, |acc, child| acc + child.length_along(parent.layout().direction.into()))
        + parent.children.len().checked_sub(1).unwrap_or(0) as f32 * parent.child_gap
}

fn fit_length(parent: &Container, axis: Axis) -> f32 {
    let length = if parent.flows_along(axis) {
        length_used_by_children(parent)
    } else {
        parent.children().iter()
            .map(|child| child.length_along(axis))
            .reduce(f32::max)
            .unwrap_or(0f32)
    };
    length + parent.additional_length(axis)
}

#[cfg(test)]
mod tests {
    use crate::{Element, UITree, length};
    use crate::layout::{apply_first_sizing_pass, FixedConstraint, SizingConstraint, Padding, layout, flex_constraint_grow_children_length, Axis, LengthConstraint};
    use crate::renderer::primitives::base::Base;
    use crate::widgets::widget;

    #[test]
    fn container_height_should_take_content_max_height_when_direction_is_left_to_right() {
        let mut tree = UITree::new();

        tree.root.layout_mut().direction = Axis::Horizontal;

        tree.add(
            widget::<Base>()
                .row()
                .width(length!(200))
                .height(length!(100))
        );

        tree.add(
            widget::<Base>()
                .row()
                .width(length!(400))
                .height(length!(200))
        );

        layout(&mut tree);

        assert_eq!((600.0, 200.0), (tree.root.width(), tree.root.height()));
    }

    #[test]
    fn container_widht_should_take_content_max_width_when_direction_is_top_to_bottom() {
        let mut tree = UITree::new();
        tree.root.layout_mut().direction = Axis::Vertical;

        tree.add(
            widget::<Base>()
                .row()
                .width(length!(200))
                .height(length!(100))
        );

        tree.add(
            widget::<Base>()
                .row()
                .width(length!(400))
                .height(length!(200))
        );

        layout(&mut tree);

        assert_eq!((400.0, 300.0), (tree.root.width(), tree.root.height()));
    }

    #[test]
    fn size_200_400_with_padding_all_10_should_be_220_420() {
        let mut tree = UITree::new();
        {
            tree.root.layout_mut().padding = Padding {
                top: 10.0,
                bottom: 10.0,
                left: 10.0,
                right: 10.0
            };

            tree.root.layout_mut().sizing = SizingConstraint {
                width: LengthConstraint::Fixed(FixedConstraint::Real(200.0)),
                height: LengthConstraint::Fixed(FixedConstraint::Real(400.0)),
            }
        }

        layout(&mut tree);

        assert_eq!((220.0, 420.0), (tree.root.width(), tree.root.height()));
    }

    #[test]
    fn child_size_50percent_200_in_parent_100_fit() {
        let mut tree = UITree::new();
        {
            tree.root.layout_mut().sizing = SizingConstraint {
                width: LengthConstraint::Fixed(FixedConstraint::Real(100.0)),
                height: LengthConstraint::Fixed(FixedConstraint::FitContent)
            }
        }

        tree.add(
            widget::<Base>()
                .row()
                .width(length!(50%))
                .height(length!(200))
        );

        layout(&mut tree);

        assert_eq!((100.0, 200.0), (tree.root.width(), tree.root.height()));
        assert_eq!((50.0, 200.0), (tree.root().children[0].width(), tree.root().children[0].height()));
    }

    #[test]
    fn container_fitting_and_child_percent_sizing_on_same_axis_should_both_be_zero() {
        let mut tree = UITree::new();
        {
            tree.root.layout_mut().sizing = SizingConstraint {
                width: LengthConstraint::Fixed(FixedConstraint::FitContent),
                height: LengthConstraint::Fixed(FixedConstraint::Real(150.0)),
            }
        }

        tree.add(
            widget::<Base>()
                .width(length!(80%))
                .height(length!(60%))
        );

        layout(&mut tree);

        assert_eq!((0.0, 150.0), (tree.root.width(), tree.root.height()));
        assert_eq!((0.0, 150.0 * 0.6), (tree.root().children[0].width(), tree.root().children[0].height()));
    }

    #[test]
    fn test_grow_element_takes_all_space() {
        let mut tree = UITree::with_dimensions(500.0, 250.0);

        tree.add(
            widget::<Base>()
                .width(length!(min() pref() max(f32::MAX)))
                .height(length!(min() pref() max(f32::MAX)))
        );


        apply_first_sizing_pass(0f32, &mut tree.root, Axis::Horizontal);
        flex_constraint_grow_children_length(tree.root_mut(), Axis::Horizontal);

        apply_first_sizing_pass(0f32, &mut tree.root, Axis::Vertical);
        flex_constraint_grow_children_length(tree.root_mut(), Axis::Vertical);

        assert_eq!((500.0, 250.0), (tree.root().width(), tree.root().height()));
        assert_eq!((500.0, 250.0), (tree.root().children[0].width(), tree.root().children[0].height()));
    }

    #[test]
    fn grow_element_should_stop_at_max_size() {
        let mut tree = UITree::with_dimensions(500.0, 250.0);

        tree.add(
            widget::<Base>()
                .width(length!(200))
                .height(length!(min() pref() max(125)))
        );


        apply_first_sizing_pass(0f32, &mut tree.root, Axis::Horizontal);
        flex_constraint_grow_children_length(tree.root_mut(), Axis::Horizontal);

        apply_first_sizing_pass(0f32, &mut tree.root, Axis::Vertical);
        flex_constraint_grow_children_length(tree.root_mut(), Axis::Vertical);

        assert_eq!((500.0, 250.0), (tree.root().width(), tree.root().height()));

        assert_eq!((200.0, 125.0), (tree.root().children[0].width(), tree.root().children[0].height()));
    }

    #[test]
    fn grow_element_should_not_overflow() {
        let mut tree = UITree::with_dimensions(500.0, 250.0);

        tree.root.layout_mut().direction = Axis::Horizontal;
        tree.root.layout_mut().padding = Padding {
            left: 5.0,
            right: 5.0,
            ..Default::default()
        };
        tree.root_mut().child_gap = 10.0;

        tree.add(
            widget::<Base>()
                .width(length!(25))
                .height(length!(25))
        );

        tree.add(
            widget::<Base>()
                .width(length!(min() pref() max(f32::MAX)))
                .height(length!(min() pref() max(f32::MAX)))
        );

        tree.add(
            widget::<Base>()
                .width(length!(25))
                .height(length!(25))
        );


        apply_first_sizing_pass(0f32, &mut tree.root, Axis::Horizontal);
        flex_constraint_grow_children_length(tree.root_mut(), Axis::Horizontal);

        apply_first_sizing_pass(0f32, &mut tree.root, Axis::Vertical);
        flex_constraint_grow_children_length(tree.root_mut(), Axis::Vertical);

        let padding = tree.root.layout().padding;
        let root_remaining_width = tree.root.width()
            - padding.left - padding.right
            - tree.root().children[0].width()
            - tree.root().children[2].width()
            - (tree.root().children.len().checked_sub(1)
            .unwrap_or(0) as f32 * tree.root().child_gap);


        assert_eq!((500.0+padding.left+padding.right, 250.0), (tree.root().width(), tree.root().height()));

        assert_eq!((25.0, 25.0), (tree.root().children[0].width(), tree.root().children[0].height()));
        assert_eq!((root_remaining_width, 250.0), (tree.root().children[1].width(), tree.root().children[1].height()));
        assert_eq!((25.0, 25.0), (tree.root().children[2].width(), tree.root().children[2].height()));
    }

    #[test]
    fn grow_elements_have_same_size() {
        let mut tree = UITree::with_dimensions(500.0, 250.0);

        tree.root.layout_mut().direction = Axis::Horizontal;
        tree.root.layout_mut().padding = Padding {
            left: 5.0,
            right: 5.0,
            ..Default::default()
        };
        tree.root_mut().child_gap = 10.0;

        tree.add(
            widget::<Base>()
                .width(length!(min() pref() max(f32::MAX)))
                .height(length!(min() pref() max(f32::MAX)))
        );

        tree.add(
            widget::<Base>()
                .width(length!(25))
                .height(length!(25))
        );

        tree.add(
            widget::<Base>()
                .width(length!(min() pref() max(f32::MAX)))
                .height(length!(min() pref() max(f32::MAX)))
        );

        apply_first_sizing_pass(0f32, &mut tree.root, Axis::Horizontal);

        let padding = tree.root.layout().padding;
        let root_remaining_width = tree.root.width()
            - (padding.left + padding.right)
            - (tree.root().children[1].width() + (tree.root().children.len().checked_sub(1)
            .unwrap_or(0) as f32 * tree.root().child_gap));

        flex_constraint_grow_children_length(tree.root_mut(), Axis::Horizontal);

        apply_first_sizing_pass(0f32, &mut tree.root, Axis::Vertical);
        flex_constraint_grow_children_length(tree.root_mut(), Axis::Vertical);

        assert_eq!((500.0+padding.left+padding.right, 250.0), (tree.root().width(), tree.root().height()));

        assert_eq!(tree.root().children[0].width(), tree.root().children[2].width());
        assert_eq!(tree.root().children[0].height(), tree.root().children[2].height());

        assert_eq!((25.0, 25.0), (tree.root().children[1].width(), tree.root().children[1].height()));

        assert_eq!(root_remaining_width / 2.0, tree.root().children[0].width());
        assert_eq!(250.0, tree.root().children[0].height());
    }
}