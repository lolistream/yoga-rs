//! Ported from `tests/YGEdgeTest.cpp`.

#[macro_use]
mod common;

use yoga::{Direction, Edge, FlexDirection, NodeRef, YG_UNDEFINED};

#[test]
fn start_overrides() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let child = NodeRef::new();
    child.set_style_flex_grow(1.0);
    child.set_style_margin(Edge::Start, 10.0);
    child.set_style_margin(Edge::Left, 20.0);
    child.set_style_margin(Edge::Right, 20.0);
    root.insert_child(&child, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert_float_eq!(10, child.layout_left());
    assert_float_eq!(20, child.layout_right());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);
    assert_float_eq!(20, child.layout_left());
    assert_float_eq!(10, child.layout_right());
}

#[test]
fn end_overrides() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let child = NodeRef::new();
    child.set_style_flex_grow(1.0);
    child.set_style_margin(Edge::End, 10.0);
    child.set_style_margin(Edge::Left, 20.0);
    child.set_style_margin(Edge::Right, 20.0);
    root.insert_child(&child, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert_float_eq!(20, child.layout_left());
    assert_float_eq!(10, child.layout_right());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);
    assert_float_eq!(10, child.layout_left());
    assert_float_eq!(20, child.layout_right());
}

#[test]
fn horizontal_overridden() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let child = NodeRef::new();
    child.set_style_flex_grow(1.0);
    child.set_style_margin(Edge::Horizontal, 10.0);
    child.set_style_margin(Edge::Left, 20.0);
    root.insert_child(&child, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert_float_eq!(20, child.layout_left());
    assert_float_eq!(10, child.layout_right());
}

#[test]
fn vertical_overridden() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Column);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let child = NodeRef::new();
    child.set_style_flex_grow(1.0);
    child.set_style_margin(Edge::Vertical, 10.0);
    child.set_style_margin(Edge::Top, 20.0);
    root.insert_child(&child, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert_float_eq!(20, child.layout_top());
    assert_float_eq!(10, child.layout_bottom());
}

#[test]
fn horizontal_overrides_all() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Column);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let child = NodeRef::new();
    child.set_style_flex_grow(1.0);
    child.set_style_margin(Edge::Horizontal, 10.0);
    child.set_style_margin(Edge::All, 20.0);
    root.insert_child(&child, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert_float_eq!(10, child.layout_left());
    assert_float_eq!(20, child.layout_top());
    assert_float_eq!(10, child.layout_right());
    assert_float_eq!(20, child.layout_bottom());
}

#[test]
fn vertical_overrides_all() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Column);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let child = NodeRef::new();
    child.set_style_flex_grow(1.0);
    child.set_style_margin(Edge::Vertical, 10.0);
    child.set_style_margin(Edge::All, 20.0);
    root.insert_child(&child, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert_float_eq!(20, child.layout_left());
    assert_float_eq!(10, child.layout_top());
    assert_float_eq!(20, child.layout_right());
    assert_float_eq!(10, child.layout_bottom());
}

#[test]
fn all_overridden() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Column);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let child = NodeRef::new();
    child.set_style_flex_grow(1.0);
    child.set_style_margin(Edge::Left, 10.0);
    child.set_style_margin(Edge::Top, 10.0);
    child.set_style_margin(Edge::Right, 10.0);
    child.set_style_margin(Edge::Bottom, 10.0);
    child.set_style_margin(Edge::All, 20.0);
    root.insert_child(&child, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert_float_eq!(10, child.layout_left());
    assert_float_eq!(10, child.layout_top());
    assert_float_eq!(10, child.layout_right());
    assert_float_eq!(10, child.layout_bottom());
}
