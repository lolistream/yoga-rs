//! Ported from `tests/generated/YGPaddingTest.cpp` (upstream, generated).

#[macro_use]
mod common;

use yoga::{Align, ConfigRef, Direction, Edge, Justify, NodeRef, PositionType, YG_UNDEFINED};

fn config_new() -> ConfigRef {
    yoga::config::new_config()
}
fn node_new(cfg: &ConfigRef) -> NodeRef {
    NodeRef::with_config(cfg.clone())
}

#[test]
fn padding_no_size() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_padding(Edge::All, 10.0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(20, root.layout_width());
    assert_float_eq!(20, root.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(20, root.layout_width());
    assert_float_eq!(20, root.layout_height());
}

#[test]
fn padding_container_match_child() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_padding(Edge::All, 10.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(30, root.layout_width());
    assert_float_eq!(30, root.layout_height());

    assert_float_eq!(10, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(30, root.layout_width());
    assert_float_eq!(30, root.layout_height());

    assert_float_eq!(10, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());
}

#[test]
fn padding_flex_child() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::All, 10.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root_child0.set_style_flex_grow(1.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(10, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(80, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(80, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(80, root_child0.layout_height());
}

#[test]
fn padding_stretch_child() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::All, 10.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(10, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(80, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(10, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(80, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());
}

#[test]
fn padding_center_child() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::Start, 10.0);
    root.set_style_padding(Edge::End, 20.0);
    root.set_style_padding(Edge::Bottom, 20.0);
    root.set_style_align_items(Align::Center);
    root.set_style_justify_content(Justify::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(40, root_child0.layout_left());
    assert_float_eq!(35, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(50, root_child0.layout_left());
    assert_float_eq!(35, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());
}

#[test]
fn child_with_padding_align_end() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);
    root.set_style_justify_content(Justify::FlexEnd);
    root.set_style_align_items(Align::FlexEnd);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(100.0);
    root_child0.set_style_padding(Edge::All, 20.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(100, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(100, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());
}

#[test]
fn physical_and_relative_edge_defined() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);
    root.set_style_padding(Edge::Left, 20.0);
    root.set_style_padding(Edge::End, 50.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width_percent(100.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(20, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(130, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(50, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(150, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());
}
