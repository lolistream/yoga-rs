//! Ported from `tests/YGStyleTest.cpp`.

#[macro_use]
mod common;

use yoga::{Direction, FlexDirection, NodeRef, Unit, YG_UNDEFINED};

#[test]
fn copy_style_same() {
    let node0 = NodeRef::new();
    let node1 = NodeRef::new();
    node0.copy_style_from(&node1);
}

#[test]
fn copy_style_modified() {
    let node0 = NodeRef::new();
    assert_eq!(FlexDirection::Column, node0.style_flex_direction());
    assert!(node0.style_max_height().unit == Unit::Undefined);

    let node1 = NodeRef::new();
    node1.set_style_flex_direction(FlexDirection::Row);
    node1.set_style_max_height(10.0);

    node0.copy_style_from(&node1);
    assert_eq!(FlexDirection::Row, node0.style_flex_direction());
    assert_float_eq!(10.0, node0.style_max_height().value);
}

#[test]
fn copy_style_modified_same() {
    let node0 = NodeRef::new();
    node0.set_style_flex_direction(FlexDirection::Row);
    node0.set_style_max_height(10.0);
    node0.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let node1 = NodeRef::new();
    node1.set_style_flex_direction(FlexDirection::Row);
    node1.set_style_max_height(10.0);

    node0.copy_style_from(&node1);
}

#[test]
fn initialise_flex_shrink_flex_grow() {
    let node0 = NodeRef::new();
    node0.set_style_flex_shrink(1.0);
    assert_eq!(1.0, node0.style_flex_shrink());

    node0.set_style_flex_shrink(YG_UNDEFINED);
    node0.set_style_flex_grow(3.0);
    // Default value is 0 if flex_shrink is undefined
    assert_eq!(0.0, node0.style_flex_shrink());
    assert_eq!(3.0, node0.style_flex_grow());

    node0.set_style_flex_grow(YG_UNDEFINED);
    node0.set_style_flex_shrink(3.0);
    assert_eq!(0.0, node0.style_flex_grow());
    assert_eq!(3.0, node0.style_flex_shrink());
}
