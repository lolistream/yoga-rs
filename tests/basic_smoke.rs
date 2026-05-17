//! Sanity smoke tests for the foundation: build, create nodes, run layout,
//! read results. These do not correspond 1:1 to upstream tests; they only
//! exercise the API surface.

use yoga::{
    Direction, FlexDirection, Justify, NodeRef, YG_UNDEFINED,
};

#[test]
fn single_node_default_layout() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(root.layout_width(), 100.0);
    assert_eq!(root.layout_height(), 100.0);
    assert_eq!(root.layout_left(), 0.0);
    assert_eq!(root.layout_top(), 0.0);
}

#[test]
fn two_children_row_layout() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(200.0);
    root.set_style_height(100.0);

    let a = NodeRef::new();
    a.set_style_width(50.0);
    a.set_style_height(50.0);
    let b = NodeRef::new();
    b.set_style_width(75.0);
    b.set_style_height(50.0);

    root.add_child(&a);
    root.add_child(&b);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(a.layout_left(), 0.0);
    assert_eq!(a.layout_top(), 0.0);
    assert_eq!(a.layout_width(), 50.0);
    assert_eq!(b.layout_left(), 50.0);
    assert_eq!(b.layout_width(), 75.0);
}

#[test]
fn justify_content_center() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_justify_content(Justify::Center);
    root.set_style_width(200.0);
    root.set_style_height(100.0);

    let a = NodeRef::new();
    a.set_style_width(50.0);
    a.set_style_height(50.0);
    root.add_child(&a);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(a.layout_left(), 75.0);
}

#[test]
fn flex_grow_distributes_remaining_space() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(200.0);
    root.set_style_height(100.0);

    let a = NodeRef::new();
    a.set_style_flex_grow(1.0);
    a.set_style_height(50.0);
    let b = NodeRef::new();
    b.set_style_flex_grow(1.0);
    b.set_style_height(50.0);

    root.add_child(&a);
    root.add_child(&b);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(a.layout_width(), 100.0);
    assert_eq!(b.layout_width(), 100.0);
    assert_eq!(a.layout_left(), 0.0);
    assert_eq!(b.layout_left(), 100.0);
}
