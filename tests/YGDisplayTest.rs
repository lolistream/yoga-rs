//! Ported from `tests/generated/YGDisplayTest.cpp` (upstream, generated).

#[macro_use]
mod common;

use yoga::{ConfigRef, Direction, Display, Edge, FlexDirection, NodeRef, PositionType, YG_UNDEFINED};

fn config_new() -> ConfigRef { yoga::config::new_config() }
fn node_new(cfg: &ConfigRef) -> NodeRef { NodeRef::with_config(cfg.clone()) }

#[test]
fn display_none() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_display(Display::None);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(0, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(0, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());
}

#[test]
fn display_none_fixed_size() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(20.0);
    root_child1.set_style_height(20.0);
    root_child1.set_style_display(Display::None);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(0, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(0, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());
}

#[test]
fn display_none_with_margin() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root_child0.set_style_height(20.0);
    root_child0.set_style_display(Display::None);
    root_child0.set_style_margin(Edge::All, 10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(1.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());
}

#[test]
fn display_none_with_child() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_shrink(1.0);
    root_child0.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_flex_shrink(1.0);
    root_child1.set_style_flex_basis_percent(0.0);
    root_child1.set_style_display(Display::None);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = node_new(&config);
    root_child1_child0.set_style_flex_grow(1.0);
    root_child1_child0.set_style_flex_shrink(1.0);
    root_child1_child0.set_style_flex_basis_percent(0.0);
    root_child1_child0.set_style_width(20.0);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child2 = node_new(&config);
    root_child2.set_style_flex_grow(1.0);
    root_child2.set_style_flex_shrink(1.0);
    root_child2.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(0, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(0, root_child1_child0.layout_width());
    assert_float_eq!(0, root_child1_child0.layout_height());

    assert_float_eq!(50, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(50, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(0, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(0, root_child1_child0.layout_width());
    assert_float_eq!(0, root_child1_child0.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn display_none_with_position() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_display(Display::None);
    root_child1.set_style_position(Edge::Top, 10.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(0, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(0, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());
}

#[test]
fn display_none_with_position_absolute() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_display(Display::None);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(100.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());
}

#[test]
fn display_contents() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_display(Display::Contents);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0.set_style_flex_shrink(1.0);
    root_child0_child0.set_style_flex_basis_percent(0.0);
    root_child0_child0.set_style_height(10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_flex_grow(1.0);
    root_child0_child1.set_style_flex_shrink(1.0);
    root_child0_child1.set_style_flex_basis_percent(0.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(50, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(50, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(50, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(50, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());
}

#[test]
fn display_contents_fixed_size() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_display(Display::Contents);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0.set_style_flex_shrink(1.0);
    root_child0_child0.set_style_flex_basis_percent(0.0);
    root_child0_child0.set_style_height(10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_flex_grow(1.0);
    root_child0_child1.set_style_flex_shrink(1.0);
    root_child0_child1.set_style_flex_basis_percent(0.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(50, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(50, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(50, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(50, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());
}

#[test]
fn display_contents_with_margin() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root_child0.set_style_height(20.0);
    root_child0.set_style_display(Display::Contents);
    root_child0.set_style_margin(Edge::All, 10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(1.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());
}

#[test]
fn display_contents_with_padding() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_display(Display::Contents);
    root_child0.set_style_padding(Edge::All, 10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0.set_style_flex_shrink(1.0);
    root_child0_child0.set_style_flex_basis_percent(0.0);
    root_child0_child0.set_style_height(10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_flex_grow(1.0);
    root_child0_child1.set_style_flex_shrink(1.0);
    root_child0_child1.set_style_flex_basis_percent(0.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(50, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(50, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(50, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(50, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());
}

#[test]
fn display_contents_with_position() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_display(Display::Contents);
    root_child0.set_style_position(Edge::Top, 10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0.set_style_flex_shrink(1.0);
    root_child0_child0.set_style_flex_basis_percent(0.0);
    root_child0_child0.set_style_height(10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_flex_grow(1.0);
    root_child0_child1.set_style_flex_shrink(1.0);
    root_child0_child1.set_style_flex_basis_percent(0.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(50, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(50, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(50, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(50, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());
}

#[test]
fn display_contents_with_position_absolute() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_display(Display::Contents);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0.set_style_flex_shrink(1.0);
    root_child0_child0.set_style_flex_basis_percent(0.0);
    root_child0_child0.set_style_height(10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_flex_grow(1.0);
    root_child0_child1.set_style_flex_shrink(1.0);
    root_child0_child1.set_style_flex_basis_percent(0.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(50, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(50, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(50, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(50, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());
}

#[test]
fn display_contents_nested() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_display(Display::Contents);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_display(Display::Contents);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0_child0.set_style_flex_shrink(1.0);
    root_child0_child0_child0.set_style_flex_basis_percent(0.0);
    root_child0_child0_child0.set_style_height(10.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child0_child1 = node_new(&config);
    root_child0_child0_child1.set_style_flex_grow(1.0);
    root_child0_child0_child1.set_style_flex_shrink(1.0);
    root_child0_child0_child1.set_style_flex_basis_percent(0.0);
    root_child0_child0_child1.set_style_height(20.0);
    root_child0_child0.insert_child(&root_child0_child0_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0_child0.layout_height());

    assert_float_eq!(50, root_child0_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child0_child1.layout_top());
    assert_float_eq!(50, root_child0_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child0_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0.layout_height());

    assert_float_eq!(50, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child0_child1.layout_top());
    assert_float_eq!(50, root_child0_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child0_child1.layout_height());
}

#[test]
fn display_contents_with_siblings() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_shrink(1.0);
    root_child0.set_style_flex_basis_percent(0.0);
    root_child0.set_style_height(30.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_display(Display::Contents);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = node_new(&config);
    root_child1_child0.set_style_flex_grow(1.0);
    root_child1_child0.set_style_flex_shrink(1.0);
    root_child1_child0.set_style_flex_basis_percent(0.0);
    root_child1_child0.set_style_height(10.0);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = node_new(&config);
    root_child1_child1.set_style_flex_grow(1.0);
    root_child1_child1.set_style_flex_shrink(1.0);
    root_child1_child1.set_style_flex_basis_percent(0.0);
    root_child1_child1.set_style_height(20.0);
    root_child1.insert_child(&root_child1_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_flex_grow(1.0);
    root_child2.set_style_flex_shrink(1.0);
    root_child2.set_style_flex_basis_percent(0.0);
    root_child2.set_style_height(30.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(25, root_child0.layout_width());
    assert_float_eq!(30, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(0, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(25, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(25, root_child1_child0.layout_width());
    assert_float_eq!(10, root_child1_child0.layout_height());

    assert_float_eq!(50, root_child1_child1.layout_left());
    assert_float_eq!(0, root_child1_child1.layout_top());
    assert_float_eq!(25, root_child1_child1.layout_width());
    assert_float_eq!(20, root_child1_child1.layout_height());

    assert_float_eq!(75, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(25, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(75, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(25, root_child0.layout_width());
    assert_float_eq!(30, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(0, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(50, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(25, root_child1_child0.layout_width());
    assert_float_eq!(10, root_child1_child0.layout_height());

    assert_float_eq!(25, root_child1_child1.layout_left());
    assert_float_eq!(0, root_child1_child1.layout_top());
    assert_float_eq!(25, root_child1_child1.layout_width());
    assert_float_eq!(20, root_child1_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(25, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());
}
