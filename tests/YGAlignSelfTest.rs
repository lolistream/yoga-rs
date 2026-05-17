//! Ported from `tests/generated/YGAlignSelfTest.cpp` (upstream, generated).

#[macro_use]
mod common;

use yoga::{Align, ConfigRef, Direction, FlexDirection, NodeRef, PositionType, YG_UNDEFINED};

fn config_new() -> ConfigRef { yoga::config::new_config() }
fn node_new(cfg: &ConfigRef) -> NodeRef { NodeRef::with_config(cfg.clone()) }

#[test]
fn align_self_center() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root_child0.set_style_width(10.0);
    root_child0.set_style_align_self(Align::Center);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(45, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(45, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());
}

#[test]
fn align_self_flex_end() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root_child0.set_style_width(10.0);
    root_child0.set_style_align_self(Align::FlexEnd);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());
}

#[test]
fn align_self_flex_start() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root_child0.set_style_width(10.0);
    root_child0.set_style_align_self(Align::FlexStart);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());
}

#[test]
fn align_self_flex_end_override_flex_start() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_align_items(Align::FlexStart);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root_child0.set_style_width(10.0);
    root_child0.set_style_align_self(Align::FlexEnd);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());
}

#[test]
fn align_self_baseline() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root_child0.set_style_align_self(Align::Baseline);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(20.0);
    root_child1.set_style_align_self(Align::Baseline);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = node_new(&config);
    root_child1_child0.set_style_width(50.0);
    root_child1_child0.set_style_height(10.0);
    root_child1.insert_child(&root_child1_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(40, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(50, root_child1_child0.layout_width());
    assert_float_eq!(10, root_child1_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(50, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(40, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(50, root_child1_child0.layout_width());
    assert_float_eq!(10, root_child1_child0.layout_height());
}
