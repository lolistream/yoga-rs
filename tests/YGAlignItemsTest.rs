//! Ported from `tests/generated/YGAlignItemsTest.cpp` (upstream, generated).

#[macro_use]
mod common;

use yoga::{
    Align, ConfigRef, Direction, Edge, FlexDirection, Justify, NodeRef, PositionType, Wrap,
    YG_UNDEFINED,
};

fn config_new() -> ConfigRef { yoga::config::new_config() }
fn node_new(cfg: &ConfigRef) -> NodeRef { NodeRef::with_config(cfg.clone()) }

#[test]
fn align_items_stretch() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());
}

#[test]
fn align_items_center() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_align_items(Align::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root_child0.set_style_width(10.0);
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
fn align_items_flex_start() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_align_items(Align::FlexStart);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root_child0.set_style_width(10.0);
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
fn align_items_flex_end() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_align_items(Align::FlexEnd);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root_child0.set_style_width(10.0);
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
fn align_baseline() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(20.0);
    root.insert_child(&root_child1, 1);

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
    assert_float_eq!(30, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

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
    assert_float_eq!(30, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());
}

#[test]
fn align_baseline_child() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(20.0);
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

#[test]
fn align_baseline_child_multiline() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(60.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(25.0);
    root_child1.set_style_flex_wrap(Wrap::Wrap);
    root_child1.set_style_flex_direction(FlexDirection::Row);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = node_new(&config);
    root_child1_child0.set_style_width(25.0);
    root_child1_child0.set_style_height(20.0);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = node_new(&config);
    root_child1_child1.set_style_width(25.0);
    root_child1_child1.set_style_height(10.0);
    root_child1.insert_child(&root_child1_child1, 1);

    let root_child1_child2 = node_new(&config);
    root_child1_child2.set_style_width(25.0);
    root_child1_child2.set_style_height(20.0);
    root_child1.insert_child(&root_child1_child2, 2);

    let root_child1_child3 = node_new(&config);
    root_child1_child3.set_style_width(25.0);
    root_child1_child3.set_style_height(10.0);
    root_child1.insert_child(&root_child1_child3, 3);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(60, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(40, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(25, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(25, root_child1_child0.layout_width());
    assert_float_eq!(20, root_child1_child0.layout_height());

    assert_float_eq!(25, root_child1_child1.layout_left());
    assert_float_eq!(0, root_child1_child1.layout_top());
    assert_float_eq!(25, root_child1_child1.layout_width());
    assert_float_eq!(10, root_child1_child1.layout_height());

    assert_float_eq!(0, root_child1_child2.layout_left());
    assert_float_eq!(20, root_child1_child2.layout_top());
    assert_float_eq!(25, root_child1_child2.layout_width());
    assert_float_eq!(20, root_child1_child2.layout_height());

    assert_float_eq!(25, root_child1_child3.layout_left());
    assert_float_eq!(20, root_child1_child3.layout_top());
    assert_float_eq!(25, root_child1_child3.layout_width());
    assert_float_eq!(10, root_child1_child3.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(50, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(60, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(40, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(25, root_child1.layout_height());

    assert_float_eq!(25, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(25, root_child1_child0.layout_width());
    assert_float_eq!(20, root_child1_child0.layout_height());

    assert_float_eq!(0, root_child1_child1.layout_left());
    assert_float_eq!(0, root_child1_child1.layout_top());
    assert_float_eq!(25, root_child1_child1.layout_width());
    assert_float_eq!(10, root_child1_child1.layout_height());

    assert_float_eq!(25, root_child1_child2.layout_left());
    assert_float_eq!(20, root_child1_child2.layout_top());
    assert_float_eq!(25, root_child1_child2.layout_width());
    assert_float_eq!(20, root_child1_child2.layout_height());

    assert_float_eq!(0, root_child1_child3.layout_left());
    assert_float_eq!(20, root_child1_child3.layout_top());
    assert_float_eq!(25, root_child1_child3.layout_width());
    assert_float_eq!(10, root_child1_child3.layout_height());
}

#[test]
fn align_baseline_child_multiline_override() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(60.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(25.0);
    root_child1.set_style_flex_wrap(Wrap::Wrap);
    root_child1.set_style_flex_direction(FlexDirection::Row);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = node_new(&config);
    root_child1_child0.set_style_width(25.0);
    root_child1_child0.set_style_height(20.0);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = node_new(&config);
    root_child1_child1.set_style_width(25.0);
    root_child1_child1.set_style_height(10.0);
    root_child1_child1.set_style_align_self(Align::Baseline);
    root_child1.insert_child(&root_child1_child1, 1);

    let root_child1_child2 = node_new(&config);
    root_child1_child2.set_style_width(25.0);
    root_child1_child2.set_style_height(20.0);
    root_child1.insert_child(&root_child1_child2, 2);

    let root_child1_child3 = node_new(&config);
    root_child1_child3.set_style_width(25.0);
    root_child1_child3.set_style_height(10.0);
    root_child1_child3.set_style_align_self(Align::Baseline);
    root_child1.insert_child(&root_child1_child3, 3);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(60, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(25, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(25, root_child1_child0.layout_width());
    assert_float_eq!(20, root_child1_child0.layout_height());

    assert_float_eq!(25, root_child1_child1.layout_left());
    assert_float_eq!(0, root_child1_child1.layout_top());
    assert_float_eq!(25, root_child1_child1.layout_width());
    assert_float_eq!(10, root_child1_child1.layout_height());

    assert_float_eq!(0, root_child1_child2.layout_left());
    assert_float_eq!(20, root_child1_child2.layout_top());
    assert_float_eq!(25, root_child1_child2.layout_width());
    assert_float_eq!(20, root_child1_child2.layout_height());

    assert_float_eq!(25, root_child1_child3.layout_left());
    assert_float_eq!(20, root_child1_child3.layout_top());
    assert_float_eq!(25, root_child1_child3.layout_width());
    assert_float_eq!(10, root_child1_child3.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(50, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(60, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(25, root_child1.layout_height());

    assert_float_eq!(25, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(25, root_child1_child0.layout_width());
    assert_float_eq!(20, root_child1_child0.layout_height());

    assert_float_eq!(0, root_child1_child1.layout_left());
    assert_float_eq!(0, root_child1_child1.layout_top());
    assert_float_eq!(25, root_child1_child1.layout_width());
    assert_float_eq!(10, root_child1_child1.layout_height());

    assert_float_eq!(25, root_child1_child2.layout_left());
    assert_float_eq!(20, root_child1_child2.layout_top());
    assert_float_eq!(25, root_child1_child2.layout_width());
    assert_float_eq!(20, root_child1_child2.layout_height());

    assert_float_eq!(0, root_child1_child3.layout_left());
    assert_float_eq!(20, root_child1_child3.layout_top());
    assert_float_eq!(25, root_child1_child3.layout_width());
    assert_float_eq!(10, root_child1_child3.layout_height());
}

#[test]
fn align_baseline_child_multiline_no_override_on_secondline() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(60.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(25.0);
    root_child1.set_style_flex_wrap(Wrap::Wrap);
    root_child1.set_style_flex_direction(FlexDirection::Row);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = node_new(&config);
    root_child1_child0.set_style_width(25.0);
    root_child1_child0.set_style_height(20.0);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = node_new(&config);
    root_child1_child1.set_style_width(25.0);
    root_child1_child1.set_style_height(10.0);
    root_child1.insert_child(&root_child1_child1, 1);

    let root_child1_child2 = node_new(&config);
    root_child1_child2.set_style_width(25.0);
    root_child1_child2.set_style_height(20.0);
    root_child1.insert_child(&root_child1_child2, 2);

    let root_child1_child3 = node_new(&config);
    root_child1_child3.set_style_width(25.0);
    root_child1_child3.set_style_height(10.0);
    root_child1_child3.set_style_align_self(Align::Baseline);
    root_child1.insert_child(&root_child1_child3, 3);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(60, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(40, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(25, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(25, root_child1_child0.layout_width());
    assert_float_eq!(20, root_child1_child0.layout_height());

    assert_float_eq!(25, root_child1_child1.layout_left());
    assert_float_eq!(0, root_child1_child1.layout_top());
    assert_float_eq!(25, root_child1_child1.layout_width());
    assert_float_eq!(10, root_child1_child1.layout_height());

    assert_float_eq!(0, root_child1_child2.layout_left());
    assert_float_eq!(20, root_child1_child2.layout_top());
    assert_float_eq!(25, root_child1_child2.layout_width());
    assert_float_eq!(20, root_child1_child2.layout_height());

    assert_float_eq!(25, root_child1_child3.layout_left());
    assert_float_eq!(20, root_child1_child3.layout_top());
    assert_float_eq!(25, root_child1_child3.layout_width());
    assert_float_eq!(10, root_child1_child3.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(50, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(60, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(40, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(25, root_child1.layout_height());

    assert_float_eq!(25, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(25, root_child1_child0.layout_width());
    assert_float_eq!(20, root_child1_child0.layout_height());

    assert_float_eq!(0, root_child1_child1.layout_left());
    assert_float_eq!(0, root_child1_child1.layout_top());
    assert_float_eq!(25, root_child1_child1.layout_width());
    assert_float_eq!(10, root_child1_child1.layout_height());

    assert_float_eq!(25, root_child1_child2.layout_left());
    assert_float_eq!(20, root_child1_child2.layout_top());
    assert_float_eq!(25, root_child1_child2.layout_width());
    assert_float_eq!(20, root_child1_child2.layout_height());

    assert_float_eq!(0, root_child1_child3.layout_left());
    assert_float_eq!(20, root_child1_child3.layout_top());
    assert_float_eq!(25, root_child1_child3.layout_width());
    assert_float_eq!(10, root_child1_child3.layout_height());
}

#[test]
fn align_baseline_child_top() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root_child0.set_style_position(Edge::Top, 10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(20.0);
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
    assert_float_eq!(10, root_child0.layout_top());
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
    assert_float_eq!(10, root_child0.layout_top());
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

#[test]
fn align_baseline_child_top2() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(20.0);
    root_child1.set_style_position(Edge::Top, 5.0);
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
    assert_float_eq!(45, root_child1.layout_top());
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
    assert_float_eq!(45, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(50, root_child1_child0.layout_width());
    assert_float_eq!(10, root_child1_child0.layout_height());
}

#[test]
fn align_baseline_double_nested_child() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(50.0);
    root_child0_child0.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(20.0);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = node_new(&config);
    root_child1_child0.set_style_width(50.0);
    root_child1_child0.set_style_height(15.0);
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

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(5, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(50, root_child1_child0.layout_width());
    assert_float_eq!(15, root_child1_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(50, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(5, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(50, root_child1_child0.layout_width());
    assert_float_eq!(15, root_child1_child0.layout_height());
}

#[test]
fn align_baseline_column() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_align_items(Align::Baseline);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(20.0);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(50, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());
}

#[test]
fn align_baseline_child_margin() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root_child0.set_style_margin(Edge::All, 5.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(20.0);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = node_new(&config);
    root_child1_child0.set_style_width(50.0);
    root_child1_child0.set_style_height(10.0);
    root_child1_child0.set_style_margin(Edge::All, 1.0);
    root_child1.insert_child(&root_child1_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(5, root_child0.layout_left());
    assert_float_eq!(5, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(60, root_child1.layout_left());
    assert_float_eq!(44, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(1, root_child1_child0.layout_left());
    assert_float_eq!(1, root_child1_child0.layout_top());
    assert_float_eq!(50, root_child1_child0.layout_width());
    assert_float_eq!(10, root_child1_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(45, root_child0.layout_left());
    assert_float_eq!(5, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(-10, root_child1.layout_left());
    assert_float_eq!(44, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(-1, root_child1_child0.layout_left());
    assert_float_eq!(1, root_child1_child0.layout_top());
    assert_float_eq!(50, root_child1_child0.layout_width());
    assert_float_eq!(10, root_child1_child0.layout_height());
}

#[test]
fn align_baseline_child_padding() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::All, 5.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(20.0);
    root_child1.set_style_padding(Edge::All, 5.0);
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

    assert_float_eq!(5, root_child0.layout_left());
    assert_float_eq!(5, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(55, root_child1.layout_left());
    assert_float_eq!(40, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(5, root_child1_child0.layout_left());
    assert_float_eq!(5, root_child1_child0.layout_top());
    assert_float_eq!(50, root_child1_child0.layout_width());
    assert_float_eq!(10, root_child1_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(45, root_child0.layout_left());
    assert_float_eq!(5, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(-5, root_child1.layout_left());
    assert_float_eq!(40, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(-5, root_child1_child0.layout_left());
    assert_float_eq!(5, root_child1_child0.layout_top());
    assert_float_eq!(50, root_child1_child0.layout_width());
    assert_float_eq!(10, root_child1_child0.layout_height());
}

#[test]
fn align_baseline_multiline() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(20.0);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = node_new(&config);
    root_child1_child0.set_style_width(50.0);
    root_child1_child0.set_style_height(10.0);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root_child2.set_style_height(20.0);
    root.insert_child(&root_child2, 2);

    let root_child2_child0 = node_new(&config);
    root_child2_child0.set_style_width(50.0);
    root_child2_child0.set_style_height(10.0);
    root_child2.insert_child(&root_child2_child0, 0);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root_child3.set_style_height(50.0);
    root.insert_child(&root_child3, 3);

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

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(100, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    assert_float_eq!(0, root_child2_child0.layout_left());
    assert_float_eq!(0, root_child2_child0.layout_top());
    assert_float_eq!(50, root_child2_child0.layout_width());
    assert_float_eq!(10, root_child2_child0.layout_height());

    assert_float_eq!(50, root_child3.layout_left());
    assert_float_eq!(60, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(50, root_child3.layout_height());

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

    assert_float_eq!(50, root_child2.layout_left());
    assert_float_eq!(100, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    assert_float_eq!(0, root_child2_child0.layout_left());
    assert_float_eq!(0, root_child2_child0.layout_top());
    assert_float_eq!(50, root_child2_child0.layout_width());
    assert_float_eq!(10, root_child2_child0.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(60, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(50, root_child3.layout_height());
}

#[test]
fn align_baseline_multiline_column() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_align_items(Align::Baseline);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(30.0);
    root_child1.set_style_height(50.0);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = node_new(&config);
    root_child1_child0.set_style_width(20.0);
    root_child1_child0.set_style_height(20.0);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(40.0);
    root_child2.set_style_height(70.0);
    root.insert_child(&root_child2, 2);

    let root_child2_child0 = node_new(&config);
    root_child2_child0.set_style_width(10.0);
    root_child2_child0.set_style_height(10.0);
    root_child2.insert_child(&root_child2_child0, 0);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root_child3.set_style_height(20.0);
    root.insert_child(&root_child3, 3);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(50, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(20, root_child1_child0.layout_width());
    assert_float_eq!(20, root_child1_child0.layout_height());

    assert_float_eq!(50, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(70, root_child2.layout_height());

    assert_float_eq!(0, root_child2_child0.layout_left());
    assert_float_eq!(0, root_child2_child0.layout_top());
    assert_float_eq!(10, root_child2_child0.layout_width());
    assert_float_eq!(10, root_child2_child0.layout_height());

    assert_float_eq!(50, root_child3.layout_left());
    assert_float_eq!(70, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(50, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(50, root_child1.layout_height());

    assert_float_eq!(10, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(20, root_child1_child0.layout_width());
    assert_float_eq!(20, root_child1_child0.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(70, root_child2.layout_height());

    assert_float_eq!(30, root_child2_child0.layout_left());
    assert_float_eq!(0, root_child2_child0.layout_top());
    assert_float_eq!(10, root_child2_child0.layout_width());
    assert_float_eq!(10, root_child2_child0.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(70, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());
}

#[test]
fn align_baseline_multiline_column2() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_align_items(Align::Baseline);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(30.0);
    root_child1.set_style_height(50.0);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = node_new(&config);
    root_child1_child0.set_style_width(20.0);
    root_child1_child0.set_style_height(20.0);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(40.0);
    root_child2.set_style_height(70.0);
    root.insert_child(&root_child2, 2);

    let root_child2_child0 = node_new(&config);
    root_child2_child0.set_style_width(10.0);
    root_child2_child0.set_style_height(10.0);
    root_child2.insert_child(&root_child2_child0, 0);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root_child3.set_style_height(20.0);
    root.insert_child(&root_child3, 3);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(50, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(20, root_child1_child0.layout_width());
    assert_float_eq!(20, root_child1_child0.layout_height());

    assert_float_eq!(50, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(70, root_child2.layout_height());

    assert_float_eq!(0, root_child2_child0.layout_left());
    assert_float_eq!(0, root_child2_child0.layout_top());
    assert_float_eq!(10, root_child2_child0.layout_width());
    assert_float_eq!(10, root_child2_child0.layout_height());

    assert_float_eq!(50, root_child3.layout_left());
    assert_float_eq!(70, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(50, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(50, root_child1.layout_height());

    assert_float_eq!(10, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(20, root_child1_child0.layout_width());
    assert_float_eq!(20, root_child1_child0.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(70, root_child2.layout_height());

    assert_float_eq!(30, root_child2_child0.layout_left());
    assert_float_eq!(0, root_child2_child0.layout_top());
    assert_float_eq!(10, root_child2_child0.layout_width());
    assert_float_eq!(10, root_child2_child0.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(70, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());
}

#[test]
fn align_baseline_multiline_row_and_column() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(50.0);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = node_new(&config);
    root_child1_child0.set_style_width(50.0);
    root_child1_child0.set_style_height(10.0);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root_child2.set_style_height(20.0);
    root.insert_child(&root_child2, 2);

    let root_child2_child0 = node_new(&config);
    root_child2_child0.set_style_width(50.0);
    root_child2_child0.set_style_height(10.0);
    root_child2.insert_child(&root_child2_child0, 0);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root_child3.set_style_height(20.0);
    root.insert_child(&root_child3, 3);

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
    assert_float_eq!(50, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(50, root_child1_child0.layout_width());
    assert_float_eq!(10, root_child1_child0.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(100, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    assert_float_eq!(0, root_child2_child0.layout_left());
    assert_float_eq!(0, root_child2_child0.layout_top());
    assert_float_eq!(50, root_child2_child0.layout_width());
    assert_float_eq!(10, root_child2_child0.layout_height());

    assert_float_eq!(50, root_child3.layout_left());
    assert_float_eq!(90, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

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
    assert_float_eq!(50, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(50, root_child1_child0.layout_width());
    assert_float_eq!(10, root_child1_child0.layout_height());

    assert_float_eq!(50, root_child2.layout_left());
    assert_float_eq!(100, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    assert_float_eq!(0, root_child2_child0.layout_left());
    assert_float_eq!(0, root_child2_child0.layout_top());
    assert_float_eq!(50, root_child2_child0.layout_width());
    assert_float_eq!(10, root_child2_child0.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(90, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());
}

#[test]
fn align_items_center_child_with_margin_bigger_than_parent() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(52.0);
    root.set_style_width(52.0);
    root.set_style_align_items(Align::Center);
    root.set_style_justify_content(Justify::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_align_items(Align::Center);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(52.0);
    root_child0_child0.set_style_height(52.0);
    root_child0_child0.set_style_margin(Edge::Left, 10.0);
    root_child0_child0.set_style_margin(Edge::Right, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(52, root.layout_width());
    assert_float_eq!(52, root.layout_height());

    assert_float_eq!(-10, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(72, root_child0.layout_width());
    assert_float_eq!(52, root_child0.layout_height());

    assert_float_eq!(10, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(52, root_child0_child0.layout_width());
    assert_float_eq!(52, root_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(52, root.layout_width());
    assert_float_eq!(52, root.layout_height());

    assert_float_eq!(-10, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(72, root_child0.layout_width());
    assert_float_eq!(52, root_child0.layout_height());

    assert_float_eq!(10, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(52, root_child0_child0.layout_width());
    assert_float_eq!(52, root_child0_child0.layout_height());
}

#[test]
fn align_items_flex_end_child_with_margin_bigger_than_parent() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(52.0);
    root.set_style_width(52.0);
    root.set_style_align_items(Align::Center);
    root.set_style_justify_content(Justify::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_align_items(Align::FlexEnd);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(52.0);
    root_child0_child0.set_style_height(52.0);
    root_child0_child0.set_style_margin(Edge::Left, 10.0);
    root_child0_child0.set_style_margin(Edge::Right, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(52, root.layout_width());
    assert_float_eq!(52, root.layout_height());

    assert_float_eq!(-10, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(72, root_child0.layout_width());
    assert_float_eq!(52, root_child0.layout_height());

    assert_float_eq!(10, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(52, root_child0_child0.layout_width());
    assert_float_eq!(52, root_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(52, root.layout_width());
    assert_float_eq!(52, root.layout_height());

    assert_float_eq!(-10, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(72, root_child0.layout_width());
    assert_float_eq!(52, root_child0.layout_height());

    assert_float_eq!(10, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(52, root_child0_child0.layout_width());
    assert_float_eq!(52, root_child0_child0.layout_height());
}

#[test]
fn align_items_center_child_without_margin_bigger_than_parent() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(52.0);
    root.set_style_width(52.0);
    root.set_style_align_items(Align::Center);
    root.set_style_justify_content(Justify::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_align_items(Align::Center);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(72.0);
    root_child0_child0.set_style_height(72.0);
    root_child0.insert_child(&root_child0_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(52, root.layout_width());
    assert_float_eq!(52, root.layout_height());

    assert_float_eq!(-10, root_child0.layout_left());
    assert_float_eq!(-10, root_child0.layout_top());
    assert_float_eq!(72, root_child0.layout_width());
    assert_float_eq!(72, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(72, root_child0_child0.layout_width());
    assert_float_eq!(72, root_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(52, root.layout_width());
    assert_float_eq!(52, root.layout_height());

    assert_float_eq!(-10, root_child0.layout_left());
    assert_float_eq!(-10, root_child0.layout_top());
    assert_float_eq!(72, root_child0.layout_width());
    assert_float_eq!(72, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(72, root_child0_child0.layout_width());
    assert_float_eq!(72, root_child0_child0.layout_height());
}

#[test]
fn align_items_flex_end_child_without_margin_bigger_than_parent() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(52.0);
    root.set_style_width(52.0);
    root.set_style_align_items(Align::Center);
    root.set_style_justify_content(Justify::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_align_items(Align::FlexEnd);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(72.0);
    root_child0_child0.set_style_height(72.0);
    root_child0.insert_child(&root_child0_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(52, root.layout_width());
    assert_float_eq!(52, root.layout_height());

    assert_float_eq!(-10, root_child0.layout_left());
    assert_float_eq!(-10, root_child0.layout_top());
    assert_float_eq!(72, root_child0.layout_width());
    assert_float_eq!(72, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(72, root_child0_child0.layout_width());
    assert_float_eq!(72, root_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(52, root.layout_width());
    assert_float_eq!(52, root.layout_height());

    assert_float_eq!(-10, root_child0.layout_left());
    assert_float_eq!(-10, root_child0.layout_top());
    assert_float_eq!(72, root_child0.layout_width());
    assert_float_eq!(72, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(72, root_child0_child0.layout_width());
    assert_float_eq!(72, root_child0_child0.layout_height());
}

#[test]
fn align_center_should_size_based_on_content() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_align_items(Align::Center);
    root.set_style_margin(Edge::Top, 20.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_shrink(1.0);
    root_child0.set_style_justify_content(Justify::Center);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0.set_style_flex_shrink(1.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_width(20.0);
    root_child0_child0_child0.set_style_height(20.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(20, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(40, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(20, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(20, root_child0_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(20, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(40, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(20, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(20, root_child0_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0_child0.layout_height());
}

#[test]
fn align_stretch_should_size_based_on_parent() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_margin(Edge::Top, 20.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_shrink(1.0);
    root_child0.set_style_justify_content(Justify::Center);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0.set_style_flex_shrink(1.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_width(20.0);
    root_child0_child0_child0.set_style_height(20.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(20, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(100, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(20, root_child0_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(20, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(100, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(80, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(20, root_child0_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0_child0.layout_height());
}

#[test]
fn align_flex_start_with_shrinking_children() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(500.0);
    root.set_style_width(500.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_align_items(Align::FlexStart);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0.set_style_flex_shrink(1.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0_child0.set_style_flex_shrink(1.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(500, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(500, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(500, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0_child0.layout_height());
}

#[test]
fn align_flex_start_with_stretching_children() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(500.0);
    root.set_style_width(500.0);

    let root_child0 = node_new(&config);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0.set_style_flex_shrink(1.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0_child0.set_style_flex_shrink(1.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(500, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(500, root_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(500, root_child0_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(500, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(500, root_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(500, root_child0_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0_child0.layout_height());
}

#[test]
fn align_flex_start_with_shrinking_children_with_stretch() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(500.0);
    root.set_style_width(500.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_align_items(Align::FlexStart);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0.set_style_flex_shrink(1.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0_child0.set_style_flex_shrink(1.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(500, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(500, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(500, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0_child0.layout_height());
}

#[test]
fn align_flex_end_with_row_reverse() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(75.0);
    root.set_style_align_items(Align::FlexEnd);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root_child0.set_style_margin(Edge::Right, 5.0);
    root_child0.set_style_margin(Edge::Left, 3.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(50.0);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(75, root.layout_height());

    assert_float_eq!(3, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(58, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(50, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(75, root.layout_height());

    assert_float_eq!(45, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(-8, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(50, root_child1.layout_height());
}

#[test]
fn align_stretch_with_row_reverse() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(75.0);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root_child0.set_style_margin(Edge::Right, 5.0);
    root_child0.set_style_margin(Edge::Left, 3.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(50.0);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(75, root.layout_height());

    assert_float_eq!(3, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(58, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(50, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(75, root.layout_height());

    assert_float_eq!(45, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(-8, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(50, root_child1.layout_height());
}

#[test]
fn align_items_non_stretch_s526008() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(400.0);
    root.set_style_height(400.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_align_items(Align::FlexStart);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0_child0.set_style_width(0.0);
    root_child0_child0_child0_child0.set_style_height(10.0);
    root_child0_child0_child0.insert_child(&root_child0_child0_child0_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(400, root.layout_width());
    assert_float_eq!(400, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(400, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(400, root.layout_width());
    assert_float_eq!(400, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(400, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(400, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0_child0_child0.layout_height());
}
