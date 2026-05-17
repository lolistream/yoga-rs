//! Ported from `tests/YGHadOverflowTest.cpp`.

#[macro_use]
mod common;

use yoga::{ConfigRef, Direction, Edge, FlexDirection, NodeRef, Wrap};

fn fixture() -> (ConfigRef, NodeRef) {
    let config = yoga::config::new_config();
    let root = NodeRef::with_config(config.clone());
    root.set_style_width(200.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Column);
    root.set_style_flex_wrap(Wrap::NoWrap);
    (config, root)
}

#[test]
fn children_overflow_no_wrap_and_no_flex_children() {
    let (config, root) = fixture();

    let child0 = NodeRef::with_config(config.clone());
    child0.set_style_width(80.0);
    child0.set_style_height(40.0);
    child0.set_style_margin(Edge::Top, 10.0);
    child0.set_style_margin(Edge::Bottom, 15.0);
    root.insert_child(&child0, 0);
    let child1 = NodeRef::with_config(config.clone());
    child1.set_style_width(80.0);
    child1.set_style_height(40.0);
    child1.set_style_margin(Edge::Bottom, 5.0);
    root.insert_child(&child1, 1);

    root.calculate_layout(200.0, 100.0, Direction::LTR);

    assert!(root.layout_had_overflow());
}

#[test]
fn spacing_overflow_no_wrap_and_no_flex_children() {
    let (config, root) = fixture();

    let child0 = NodeRef::with_config(config.clone());
    child0.set_style_width(80.0);
    child0.set_style_height(40.0);
    child0.set_style_margin(Edge::Top, 10.0);
    child0.set_style_margin(Edge::Bottom, 10.0);
    root.insert_child(&child0, 0);
    let child1 = NodeRef::with_config(config.clone());
    child1.set_style_width(80.0);
    child1.set_style_height(40.0);
    child1.set_style_margin(Edge::Bottom, 5.0);
    root.insert_child(&child1, 1);

    root.calculate_layout(200.0, 100.0, Direction::LTR);

    assert!(root.layout_had_overflow());
}

#[test]
fn no_overflow_no_wrap_and_flex_children() {
    let (config, root) = fixture();

    let child0 = NodeRef::with_config(config.clone());
    child0.set_style_width(80.0);
    child0.set_style_height(40.0);
    child0.set_style_margin(Edge::Top, 10.0);
    child0.set_style_margin(Edge::Bottom, 10.0);
    root.insert_child(&child0, 0);
    let child1 = NodeRef::with_config(config.clone());
    child1.set_style_width(80.0);
    child1.set_style_height(40.0);
    child1.set_style_margin(Edge::Bottom, 5.0);
    child1.set_style_flex_shrink(1.0);
    root.insert_child(&child1, 1);

    root.calculate_layout(200.0, 100.0, Direction::LTR);

    assert!(!root.layout_had_overflow());
}

#[test]
fn had_overflow_gets_reset_if_not_logger_valid() {
    let (config, root) = fixture();

    let child0 = NodeRef::with_config(config.clone());
    child0.set_style_width(80.0);
    child0.set_style_height(40.0);
    child0.set_style_margin(Edge::Top, 10.0);
    child0.set_style_margin(Edge::Bottom, 10.0);
    root.insert_child(&child0, 0);
    let child1 = NodeRef::with_config(config.clone());
    child1.set_style_width(80.0);
    child1.set_style_height(40.0);
    child1.set_style_margin(Edge::Bottom, 5.0);
    root.insert_child(&child1, 1);

    root.calculate_layout(200.0, 100.0, Direction::LTR);
    assert!(root.layout_had_overflow());

    child1.set_style_flex_shrink(1.0);
    root.calculate_layout(200.0, 100.0, Direction::LTR);
    assert!(!root.layout_had_overflow());
}

#[test]
fn spacing_overflow_in_nested_nodes() {
    let (config, root) = fixture();

    let child0 = NodeRef::with_config(config.clone());
    child0.set_style_width(80.0);
    child0.set_style_height(40.0);
    child0.set_style_margin(Edge::Top, 10.0);
    child0.set_style_margin(Edge::Bottom, 10.0);
    root.insert_child(&child0, 0);
    let child1 = NodeRef::with_config(config.clone());
    child1.set_style_width(80.0);
    child1.set_style_height(40.0);
    root.insert_child(&child1, 1);
    let child1_1 = NodeRef::with_config(config.clone());
    child1_1.set_style_width(80.0);
    child1_1.set_style_height(40.0);
    child1_1.set_style_margin(Edge::Bottom, 5.0);
    child1.insert_child(&child1_1, 0);

    root.calculate_layout(200.0, 100.0, Direction::LTR);

    assert!(root.layout_had_overflow());
}
