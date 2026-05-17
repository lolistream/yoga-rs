//! Ported from `tests/generated/YGJustifyContentTest.cpp` (upstream, generated).

#[macro_use]
mod common;

use yoga::{
    Align, ConfigRef, Direction, Edge, FlexDirection, Justify, NodeRef, PositionType, YG_UNDEFINED,
};

fn config_new() -> ConfigRef { yoga::config::new_config() }
fn node_new(cfg: &ConfigRef) -> NodeRef { NodeRef::with_config(cfg.clone()) }

#[test]
fn justify_content_row_flex_start() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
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
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(10, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(92, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(82, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(72, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());
}

#[test]
fn justify_content_row_flex_end() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_justify_content(Justify::FlexEnd);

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
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(72, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(82, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(92, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(20, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(10, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());
}

#[test]
fn justify_content_row_center() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_justify_content(Justify::Center);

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
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(36, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(46, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(56, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(56, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(46, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(36, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());
}

#[test]
fn justify_content_row_space_between() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_justify_content(Justify::SpaceBetween);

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
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(46, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(92, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(92, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(46, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());
}

#[test]
fn justify_content_row_space_around() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_justify_content(Justify::SpaceAround);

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
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(12, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(46, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(80, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(80, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(46, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(12, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());
}

#[test]
fn justify_content_column_flex_start() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);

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
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(102, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(102, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(20, root_child2.layout_top());
    assert_float_eq!(102, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(102, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(102, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(20, root_child2.layout_top());
    assert_float_eq!(102, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());
}

#[test]
fn justify_content_column_flex_end() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
    root.set_style_justify_content(Justify::FlexEnd);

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
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(72, root_child0.layout_top());
    assert_float_eq!(102, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(82, root_child1.layout_top());
    assert_float_eq!(102, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(92, root_child2.layout_top());
    assert_float_eq!(102, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(72, root_child0.layout_top());
    assert_float_eq!(102, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(82, root_child1.layout_top());
    assert_float_eq!(102, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(92, root_child2.layout_top());
    assert_float_eq!(102, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());
}

#[test]
fn justify_content_column_center() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
    root.set_style_justify_content(Justify::Center);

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
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(36, root_child0.layout_top());
    assert_float_eq!(102, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(46, root_child1.layout_top());
    assert_float_eq!(102, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(56, root_child2.layout_top());
    assert_float_eq!(102, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(36, root_child0.layout_top());
    assert_float_eq!(102, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(46, root_child1.layout_top());
    assert_float_eq!(102, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(56, root_child2.layout_top());
    assert_float_eq!(102, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());
}

#[test]
fn justify_content_column_space_between() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
    root.set_style_justify_content(Justify::SpaceBetween);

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
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(102, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(46, root_child1.layout_top());
    assert_float_eq!(102, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(92, root_child2.layout_top());
    assert_float_eq!(102, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(102, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(46, root_child1.layout_top());
    assert_float_eq!(102, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(92, root_child2.layout_top());
    assert_float_eq!(102, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());
}

#[test]
fn justify_content_column_space_around() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
    root.set_style_justify_content(Justify::SpaceAround);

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
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(12, root_child0.layout_top());
    assert_float_eq!(102, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(46, root_child1.layout_top());
    assert_float_eq!(102, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(80, root_child2.layout_top());
    assert_float_eq!(102, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(12, root_child0.layout_top());
    assert_float_eq!(102, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(46, root_child1.layout_top());
    assert_float_eq!(102, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(80, root_child2.layout_top());
    assert_float_eq!(102, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());
}

#[test]
fn justify_content_row_min_width_and_margin() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_min_width(50.0);
    root.set_style_margin(Edge::Left, 100.0);
    root.set_style_justify_content(Justify::Center);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(20.0);
    root_child0.set_style_width(20.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(100, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(50, root.layout_width());
    assert_float_eq!(20, root.layout_height());

    assert_float_eq!(15, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(100, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(50, root.layout_width());
    assert_float_eq!(20, root.layout_height());

    assert_float_eq!(15, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());
}

#[test]
fn justify_content_row_max_width_and_margin() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_max_width(80.0);
    root.set_style_margin(Edge::Left, 100.0);
    root.set_style_justify_content(Justify::Center);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(20.0);
    root_child0.set_style_width(20.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(100, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(80, root.layout_width());
    assert_float_eq!(20, root.layout_height());

    assert_float_eq!(30, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(100, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(80, root.layout_width());
    assert_float_eq!(20, root.layout_height());

    assert_float_eq!(30, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());
}

#[test]
fn justify_content_column_min_height_and_margin() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_min_height(50.0);
    root.set_style_margin(Edge::Top, 100.0);
    root.set_style_justify_content(Justify::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(20.0);
    root_child0.set_style_width(20.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(100, root.layout_top());
    assert_float_eq!(20, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(15, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(100, root.layout_top());
    assert_float_eq!(20, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(15, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());
}

#[test]
fn justify_content_column_max_height_and_margin() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_max_height(80.0);
    root.set_style_margin(Edge::Top, 100.0);
    root.set_style_justify_content(Justify::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(20.0);
    root_child0.set_style_width(20.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(100, root.layout_top());
    assert_float_eq!(20, root.layout_width());
    assert_float_eq!(80, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(30, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(100, root.layout_top());
    assert_float_eq!(20, root.layout_width());
    assert_float_eq!(80, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(30, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());
}

#[test]
fn justify_content_column_space_evenly() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
    root.set_style_justify_content(Justify::SpaceEvenly);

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
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(18, root_child0.layout_top());
    assert_float_eq!(102, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(46, root_child1.layout_top());
    assert_float_eq!(102, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(74, root_child2.layout_top());
    assert_float_eq!(102, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(18, root_child0.layout_top());
    assert_float_eq!(102, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(46, root_child1.layout_top());
    assert_float_eq!(102, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(74, root_child2.layout_top());
    assert_float_eq!(102, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());
}

#[test]
fn justify_content_row_space_evenly() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
    root.set_style_justify_content(Justify::SpaceEvenly);
    root.set_style_flex_direction(FlexDirection::Row);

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
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(26, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(51, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(0, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(77, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(0, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(77, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(51, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(0, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(26, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(0, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());
}

#[test]
fn justify_content_min_width_with_padding_child_width_greater_than_parent() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(1000.0);
    root.set_style_height(1584.0);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_align_content(Align::Stretch);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0_child0.set_style_justify_content(Justify::Center);
    root_child0_child0.set_style_align_content(Align::Stretch);
    root_child0_child0.set_style_min_width(400.0);
    root_child0_child0.set_style_padding(Edge::Left, 100.0);
    root_child0_child0.set_style_padding(Edge::Right, 100.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(100.0);
    root_child0_child0_child0.set_style_width(300.0);
    root_child0_child0_child0.set_style_align_content(Align::Stretch);
    root_child0_child0_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(1000, root.layout_width());
    assert_float_eq!(1584, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(1000, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(500, root_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0.layout_height());

    assert_float_eq!(100, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(300, root_child0_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(1000, root.layout_width());
    assert_float_eq!(1584, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(1000, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(500, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(500, root_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0.layout_height());

    assert_float_eq!(100, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(300, root_child0_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0_child0.layout_height());
}

#[test]
fn justify_content_min_width_with_padding_child_width_lower_than_parent() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(1080.0);
    root.set_style_height(1584.0);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_align_content(Align::Stretch);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0_child0.set_style_justify_content(Justify::Center);
    root_child0_child0.set_style_align_content(Align::Stretch);
    root_child0_child0.set_style_min_width(400.0);
    root_child0_child0.set_style_padding(Edge::Left, 100.0);
    root_child0_child0.set_style_padding(Edge::Right, 100.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(100.0);
    root_child0_child0_child0.set_style_width(199.0);
    root_child0_child0_child0.set_style_align_content(Align::Stretch);
    root_child0_child0_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(1080, root.layout_width());
    assert_float_eq!(1584, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(1080, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(400, root_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0.layout_height());

    assert_float_eq!(101, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(199, root_child0_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(1080, root.layout_width());
    assert_float_eq!(1584, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(1080, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(680, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(400, root_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0.layout_height());

    assert_float_eq!(101, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(199, root_child0_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0_child0.layout_height());
}

#[test]
fn justify_content_space_between_indefinite_container_dim_with_free_space() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(300.0);
    root.set_style_align_items(Align::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_min_width(200.0);
    root_child0.set_style_justify_content(Justify::SpaceBetween);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(50.0);
    root_child0_child0.set_style_height(50.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(50.0);
    root_child0_child1.set_style_height(50.0);
    root_child0.insert_child(&root_child0_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(50, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(50, root_child0_child0.layout_height());

    assert_float_eq!(150, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(50, root_child0_child1.layout_width());
    assert_float_eq!(50, root_child0_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(50, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(150, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(50, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(50, root_child0_child1.layout_width());
    assert_float_eq!(50, root_child0_child1.layout_height());
}

#[test]
fn justify_content_flex_start_row_reverse() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::RowReverse);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(20.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(20.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(80, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(60, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(40, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(20, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(40, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn justify_content_flex_end_row_reverse() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::RowReverse);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(20.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(20.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(80, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(60, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(40, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(20, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(40, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn justify_content_overflow_row_flex_start() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(40.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(40.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(40.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(40, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(80, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(62, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(40, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(22, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(-18, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());
}

#[test]
fn justify_content_overflow_row_flex_end() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_justify_content(Justify::FlexEnd);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(40.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(40.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(40.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(-18, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(40, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(22, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(62, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(80, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(40, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());
}

#[test]
fn justify_content_overflow_row_center() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_justify_content(Justify::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(40.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(40.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(40.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(-9, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(40, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(31, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(71, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(71, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(40, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(31, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(-9, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());
}

#[test]
fn justify_content_overflow_row_space_between() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_justify_content(Justify::SpaceBetween);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(40.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(40.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(40.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(40, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(80, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(62, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(40, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(22, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(-18, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());
}

#[test]
fn justify_content_overflow_row_space_around() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_justify_content(Justify::SpaceAround);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(40.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(40.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(40.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(40, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(80, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(62, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(40, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(22, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(-18, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());
}

#[test]
fn justify_content_overflow_row_space_evenly() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_justify_content(Justify::SpaceEvenly);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(40.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(40.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(40.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(40, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(80, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(62, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(40, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(22, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(-18, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());
}

#[test]
fn justify_content_overflow_row_reverse_space_around() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
    root.set_style_flex_direction(FlexDirection::RowReverse);
    root.set_style_justify_content(Justify::SpaceAround);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(40.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(40.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(40.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(80, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(40, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(-18, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(40, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(22, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(62, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());
}

#[test]
fn justify_content_overflow_row_reverse_space_evenly() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
    root.set_style_flex_direction(FlexDirection::RowReverse);
    root.set_style_justify_content(Justify::SpaceEvenly);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(40.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(40.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(40.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(80, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(40, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(-18, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(40, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(22, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(62, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());
}

#[test]
fn justify_content_overflow_row_space_evenly_auto_margin() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(102.0);
    root.set_style_height(102.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_justify_content(Justify::SpaceEvenly);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(40.0);
    root_child0.set_style_margin_auto(Edge::Right);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(40.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(40.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(40, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(80, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(102, root.layout_width());
    assert_float_eq!(102, root.layout_height());

    assert_float_eq!(62, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(40, root_child0.layout_width());
    assert_float_eq!(102, root_child0.layout_height());

    assert_float_eq!(22, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(102, root_child1.layout_height());

    assert_float_eq!(-18, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(40, root_child2.layout_width());
    assert_float_eq!(102, root_child2.layout_height());
}
