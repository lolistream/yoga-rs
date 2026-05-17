//! Ported from `tests/generated/YGFlexDirectionTest.cpp` (upstream, generated).

#[macro_use]
mod common;

use yoga::{ConfigRef, Direction, Edge, FlexDirection, NodeRef, PositionType, YG_UNDEFINED};

fn config_new() -> ConfigRef { yoga::config::new_config() }
fn node_new(cfg: &ConfigRef) -> NodeRef { NodeRef::with_config(cfg.clone()) }

#[test]
fn flex_direction_column_no_height() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(30, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(20, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(30, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(20, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());
}

#[test]
fn flex_direction_row_no_width() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(30, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(10, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(30, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(20, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(10, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn flex_direction_column() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(20, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(20, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());
}

#[test]
fn flex_direction_row() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(10, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(80, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(70, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn flex_direction_column_reverse() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::ColumnReverse);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(90, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(80, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(70, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(90, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(80, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(70, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::RowReverse);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(80, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(70, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(10, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_margin_left() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::RowReverse);
    root.set_style_margin(Edge::Left, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(100, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(80, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(70, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(100, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(10, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_margin_start() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::RowReverse);
    root.set_style_margin(Edge::Start, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(100, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(80, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(70, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(10, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_margin_right() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::RowReverse);
    root.set_style_margin(Edge::Right, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(80, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(70, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(10, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_margin_end() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::RowReverse);
    root.set_style_margin(Edge::End, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(80, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(70, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(100, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(10, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn flex_direction_column_reverse_margin_top() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::ColumnReverse);
    root.set_style_margin(Edge::Top, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(100, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(100, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(100, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(100, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(100, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(100, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(90, root_child1.layout_left());
    assert_float_eq!(100, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(90, root_child2.layout_left());
    assert_float_eq!(100, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());
}

#[test]
fn flex_direction_column_reverse_margin_bottom() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::ColumnReverse);
    root.set_style_margin(Edge::Bottom, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(100, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(100, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(100, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(100, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(90, root_child1.layout_left());
    assert_float_eq!(100, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(90, root_child2.layout_left());
    assert_float_eq!(100, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_padding_left() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::RowReverse);
    root.set_style_padding(Edge::Left, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(80, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(70, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(110, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(120, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_padding_start() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::RowReverse);
    root.set_style_padding(Edge::Start, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(80, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(70, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(10, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_padding_right() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::RowReverse);
    root.set_style_padding(Edge::Right, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(-10, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(-20, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(-30, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(10, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_padding_end() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::RowReverse);
    root.set_style_padding(Edge::End, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(-10, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(-20, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(-30, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(110, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(120, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn flex_direction_column_reverse_padding_top() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::ColumnReverse);
    root.set_style_padding(Edge::Top, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(100, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(100, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(100, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(100, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(90, root_child1.layout_left());
    assert_float_eq!(100, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(90, root_child2.layout_left());
    assert_float_eq!(100, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());
}

#[test]
fn flex_direction_column_reverse_padding_bottom() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::ColumnReverse);
    root.set_style_padding(Edge::Bottom, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(90, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(90, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_border_left() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::RowReverse);
    root.set_style_border(Edge::Left, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(80, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(70, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(110, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(120, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_border_start() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::RowReverse);
    root.set_style_border(Edge::Start, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(80, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(70, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(10, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_border_right() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::RowReverse);
    root.set_style_border(Edge::Right, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(-10, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(-20, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(-30, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(10, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_border_end() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::RowReverse);
    root.set_style_border(Edge::End, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(-10, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(-20, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(-30, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(110, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(120, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn flex_direction_column_reverse_border_top() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::ColumnReverse);
    root.set_style_border(Edge::Top, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(100, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(100, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(100, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(100, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(90, root_child1.layout_left());
    assert_float_eq!(100, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(90, root_child2.layout_left());
    assert_float_eq!(100, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());
}

#[test]
fn flex_direction_column_reverse_border_bottom() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::ColumnReverse);
    root.set_style_border(Edge::Bottom, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(90, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(90, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_pos_left() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root_child0.set_style_position(Edge::Left, 100.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0.layout_height());

    assert_float_eq!(80, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(70, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0.layout_height());

    assert_float_eq!(10, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_pos_start() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root_child0.set_style_position(Edge::Start, 100.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0.layout_height());

    assert_float_eq!(80, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(70, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(-100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0.layout_height());

    assert_float_eq!(10, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_pos_right() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root_child0.set_style_position(Edge::Right, 100.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(-100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0.layout_height());

    assert_float_eq!(80, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(70, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(-100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0.layout_height());

    assert_float_eq!(10, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_pos_end() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root_child0.set_style_position(Edge::End, 100.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(-100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0.layout_height());

    assert_float_eq!(80, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(70, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0.layout_height());

    assert_float_eq!(10, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_column_reverse_pos_top() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::ColumnReverse);
    root_child0.set_style_position(Edge::Top, 100.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(100, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(100, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(0, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(100, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(100, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(90, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_column_reverse_pos_bottom() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::ColumnReverse);
    root_child0.set_style_position(Edge::Bottom, 100.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(-100, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(100, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(0, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(-100, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(100, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(90, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_inner_pos_left() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_position(Edge::Left, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(10, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(80, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(10, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(10, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_inner_pos_right() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_position(Edge::Right, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(80, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(80, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(80, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(10, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_col_reverse_inner_pos_top() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::ColumnReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_position(Edge::Top, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(10, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(0, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(10, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(90, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_col_reverse_inner_pos_bottom() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::ColumnReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_position(Edge::Bottom, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(80, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(0, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(80, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(90, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_inner_pos_start() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_position(Edge::Start, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(10, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(80, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(80, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(10, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_inner_pos_end() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_position(Edge::End, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(80, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(80, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(10, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(10, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_inner_margin_left() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_margin(Edge::Left, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(80, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(10, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(10, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_inner_margin_right() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_margin(Edge::Right, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(80, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(80, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(10, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_col_reverse_inner_margin_top() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::ColumnReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_margin(Edge::Top, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(90, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(0, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(90, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(90, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_col_reverse_inner_margin_bottom() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::ColumnReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_margin(Edge::Bottom, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(80, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(0, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(80, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(90, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_inner_marign_start() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_margin(Edge::Start, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(80, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(10, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_inner_margin_end() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_margin(Edge::End, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(80, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(80, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(10, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(10, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_inner_border_left() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_border(Edge::Left, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(80, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(10, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_inner_border_right() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_border(Edge::Right, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(80, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(10, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_col_reverse_inner_border_top() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::ColumnReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_border(Edge::Top, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(90, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(0, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(90, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(90, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_col_reverse_inner_border_bottom() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::ColumnReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_border(Edge::Bottom, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(90, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(0, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(90, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(90, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_inner_border_start() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_border(Edge::Start, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(80, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(10, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_inner_border_end() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_border(Edge::End, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(80, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(10, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_inner_padding_left() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_padding(Edge::Left, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(80, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(10, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_inner_padding_right() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_padding(Edge::Right, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(80, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(10, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_col_reverse_inner_padding_top() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::ColumnReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_padding(Edge::Top, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(90, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(0, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(90, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(90, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_col_reverse_inner_padding_bottom() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::ColumnReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(90, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(0, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(90, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(100, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(0, root_child0_child1.layout_height());

    assert_float_eq!(90, root_child0_child2.layout_left());
    assert_float_eq!(100, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(0, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_inner_padding_start() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_padding(Edge::Start, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(80, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(10, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_row_reverse_inner_padding_end() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_padding(Edge::End, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width(10.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(90, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(80, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(10, root_child0_child1.layout_width());
    assert_float_eq!(100, root_child0_child1.layout_height());

    assert_float_eq!(10, root_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child2.layout_top());
    assert_float_eq!(10, root_child0_child2.layout_width());
    assert_float_eq!(100, root_child0_child2.layout_height());
}

#[test]
fn flex_direction_alternating_with_percent() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(300.0);
    root.set_style_width(200.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height_percent(50.0);
    root_child0.set_style_width_percent(50.0);
    root_child0.set_style_position_percent(Edge::Left, 10.0);
    root_child0.set_style_position_percent(Edge::Top, 10.0);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(20, root_child0.layout_left());
    assert_float_eq!(30, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(150, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(120, root_child0.layout_left());
    assert_float_eq!(30, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(150, root_child0.layout_height());
}
