//! Ported from `tests/YGZeroOutLayoutRecursivelyTest.cpp`.

#[macro_use]
mod common;

use yoga::{Direction, Display, Edge, FlexDirection, NodeRef};

#[test]
fn zero_out_layout() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(200.0);
    root.set_style_height(200.0);

    let child = NodeRef::new();
    root.insert_child(&child, 0);
    child.set_style_width(100.0);
    child.set_style_height(100.0);
    child.set_style_margin(Edge::Top, 10.0);
    child.set_style_padding(Edge::Top, 10.0);

    root.calculate_layout(100.0, 100.0, Direction::LTR);
    assert_float_eq!(10, child.layout_margin(Edge::Top));
    assert_float_eq!(10, child.layout_padding(Edge::Top));

    child.set_style_display(Display::None);
    root.calculate_layout(100.0, 100.0, Direction::LTR);
    assert_float_eq!(0, child.layout_margin(Edge::Top));
    assert_float_eq!(0, child.layout_padding(Edge::Top));
}
