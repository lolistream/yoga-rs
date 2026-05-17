//! Ported from `tests/generated/YGStaticPositionTest.cpp` (upstream, generated).

#[macro_use]
mod common;

use yoga::{
    Align, ConfigRef, Direction, Edge, FlexDirection, Justify, NodeRef, PositionType, YG_UNDEFINED,
};

fn config_new() -> ConfigRef { yoga::config::new_config() }
fn node_new(cfg: &ConfigRef) -> NodeRef { NodeRef::with_config(cfg.clone()) }


#[test]
fn static_position_insets_have_no_effect_left_top() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(100.0);
    root_child0.set_style_position_type(PositionType::Static);
    root_child0.set_style_position(Edge::Top, 50.0);
    root_child0.set_style_position(Edge::Left, 50.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(100.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(100.0, root_child0.layout_height());
}

#[test]
fn static_position_insets_have_no_effect_right_bottom() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(100.0);
    root_child0.set_style_position_type(PositionType::Static);
    root_child0.set_style_position(Edge::Bottom, 50.0);
    root_child0.set_style_position(Edge::Right, 50.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(100.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(100.0, root_child0.layout_height());
}

#[test]
fn static_position_absolute_child_insets_relative_to_positioned_ancestor() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_margin(Edge::Left, 100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_position(Edge::Top, 50.0);
    root_child0_child0_child0.set_style_position(Edge::Left, 50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(-50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(-50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_absolute_child_insets_relative_to_positioned_ancestor_row_reverse() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_position(Edge::Top, 50.0);
    root_child0_child0_child0.set_style_position(Edge::Left, 50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(-50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn column_reverse_static_position_absolute_child_insets_relative_to_positioned_ancestor_row_reverse() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_flex_direction(FlexDirection::ColumnReverse);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_position(Edge::Top, 50.0);
    root_child0_child0_child0.set_style_position(Edge::Left, 50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(-50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_absolute_child_insets_relative_to_positioned_ancestor_row() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_position(Edge::Top, 50.0);
    root_child0_child0_child0.set_style_position(Edge::Right, 50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn column_reverse_static_position_absolute_child_insets_relative_to_positioned_ancestor_row() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_flex_direction(FlexDirection::ColumnReverse);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_position(Edge::Top, 50.0);
    root_child0_child0_child0.set_style_position(Edge::Right, 50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_absolute_child_insets_relative_to_positioned_ancestor_column_reverse() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root_child0.set_style_flex_direction(FlexDirection::ColumnReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_position(Edge::Top, 50.0);
    root_child0_child0_child0.set_style_position(Edge::Right, 50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(-50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(-50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn column_reverse_static_position_absolute_child_insets_relative_to_positioned_ancestor_column_reverse() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root_child0.set_style_flex_direction(FlexDirection::ColumnReverse);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_flex_direction(FlexDirection::ColumnReverse);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_position(Edge::Top, 50.0);
    root_child0_child0_child0.set_style_position(Edge::Right, 50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(-50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(-50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_absolute_child_insets_relative_to_positioned_ancestor_deep() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_margin(Edge::Left, 100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(100.0);
    root_child0_child0_child0.set_style_width(100.0);
    root_child0_child0_child0.set_style_margin(Edge::Left, 100.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0_child0.set_style_height(100.0);
    root_child0_child0_child0_child0.set_style_width(100.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Left, 100.0);
    root_child0_child0_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0_child0.insert_child(&root_child0_child0_child0_child0, 0);

    let root_child0_child0_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0_child0_child0.set_style_height(100.0);
    root_child0_child0_child0_child0_child0.set_style_width(100.0);
    root_child0_child0_child0_child0_child0.set_style_margin(Edge::Left, 100.0);
    root_child0_child0_child0_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0_child0_child0.insert_child(&root_child0_child0_child0_child0_child0, 0);

    let root_child0_child0_child0_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0_child0_child0_child0.set_style_position(Edge::Top, 50.0);
    root_child0_child0_child0_child0_child0_child0.set_style_position(Edge::Left, 50.0);
    root_child0_child0_child0_child0_child0.insert_child(&root_child0_child0_child0_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0_child0_child0_child0.layout_height());

    assert_float_eq!(-350.0, root_child0_child0_child0_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0_child0_child0_child0.layout_height());

    assert_float_eq!(-50.0, root_child0_child0_child0_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0_child0_child0.layout_height());
}

#[test]
fn static_position_absolute_child_width_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width_percent(50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_relative_child_width_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width_percent(50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_static_child_width_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width_percent(50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_absolute_child_height_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height_percent(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_relative_child_height_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height_percent(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_static_child_height_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height_percent(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_absolute_child_left_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_percent(Edge::Left, 50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_relative_child_left_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_percent(Edge::Left, 50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_static_child_left_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_percent(Edge::Left, 50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_absolute_child_right_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_percent(Edge::Right, 50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(-50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_relative_child_right_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_percent(Edge::Right, 50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(-50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_static_child_right_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_percent(Edge::Right, 50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_absolute_child_top_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_percent(Edge::Top, 50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_relative_child_top_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_percent(Edge::Top, 50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_static_child_top_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_percent(Edge::Top, 50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_absolute_child_bottom_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_percent(Edge::Bottom, 50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_relative_child_bottom_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_percent(Edge::Bottom, 50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(-50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(-50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_static_child_bottom_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_percent(Edge::Bottom, 50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_absolute_child_margin_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_margin_percent(Edge::All, 50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(-50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_relative_child_margin_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_margin_percent(Edge::All, 50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_static_child_margin_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_margin_percent(Edge::All, 50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_absolute_child_padding_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_padding_percent(Edge::All, 50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(-100.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_relative_child_padding_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_padding_percent(Edge::All, 50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_static_child_padding_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_padding_percent(Edge::All, 50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_absolute_child_border_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_relative_child_border_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_static_child_border_percentage() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_absolute_child_containing_block_padding_box() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(400.0);
    root_child0.set_style_height(400.0);
    root_child0.set_style_padding(Edge::All, 100.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width_percent(50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(400.0, root.layout_width());
    assert_float_eq!(400.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(400.0, root_child0.layout_width());
    assert_float_eq!(400.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(400.0, root.layout_width());
    assert_float_eq!(400.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(400.0, root_child0.layout_width());
    assert_float_eq!(400.0, root_child0.layout_height());

    assert_float_eq!(200.0, root_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(-100.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_relative_child_containing_block_padding_box() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(400.0);
    root_child0.set_style_height(400.0);
    root_child0.set_style_padding(Edge::All, 100.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width_percent(50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(400.0, root.layout_width());
    assert_float_eq!(400.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(400.0, root_child0.layout_width());
    assert_float_eq!(400.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(400.0, root.layout_width());
    assert_float_eq!(400.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(400.0, root_child0.layout_width());
    assert_float_eq!(400.0, root_child0.layout_height());

    assert_float_eq!(200.0, root_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_static_child_containing_block_padding_box() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(400.0);
    root_child0.set_style_height(400.0);
    root_child0.set_style_padding(Edge::All, 100.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width_percent(50.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(400.0, root.layout_width());
    assert_float_eq!(400.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(400.0, root_child0.layout_width());
    assert_float_eq!(400.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(400.0, root.layout_width());
    assert_float_eq!(400.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(400.0, root_child0.layout_width());
    assert_float_eq!(400.0, root_child0.layout_height());

    assert_float_eq!(200.0, root_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_absolute_child_containing_block_content_box() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(400.0);
    root_child0.set_style_height(400.0);
    root_child0.set_style_padding(Edge::All, 100.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(50.0);
    root_child0_child0.set_style_width_percent(50.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0.insert_child(&root_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(400.0, root.layout_width());
    assert_float_eq!(400.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(400.0, root_child0.layout_width());
    assert_float_eq!(400.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(400.0, root.layout_width());
    assert_float_eq!(400.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(400.0, root_child0.layout_width());
    assert_float_eq!(400.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0.layout_height());
}

#[test]
fn static_position_relative_child_containing_block_content_box() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(400.0);
    root_child0.set_style_height(400.0);
    root_child0.set_style_padding(Edge::All, 100.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(50.0);
    root_child0_child0.set_style_width_percent(50.0);
    root_child0.insert_child(&root_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(400.0, root.layout_width());
    assert_float_eq!(400.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(400.0, root_child0.layout_width());
    assert_float_eq!(400.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(400.0, root.layout_width());
    assert_float_eq!(400.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(400.0, root_child0.layout_width());
    assert_float_eq!(400.0, root_child0.layout_height());

    assert_float_eq!(200.0, root_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0.layout_height());
}

#[test]
fn static_position_static_child_containing_block_content_box() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(400.0);
    root_child0.set_style_height(400.0);
    root_child0.set_style_padding(Edge::All, 100.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(50.0);
    root_child0_child0.set_style_width_percent(50.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(400.0, root.layout_width());
    assert_float_eq!(400.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(400.0, root_child0.layout_width());
    assert_float_eq!(400.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(400.0, root.layout_width());
    assert_float_eq!(400.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(400.0, root_child0.layout_width());
    assert_float_eq!(400.0, root_child0.layout_height());

    assert_float_eq!(200.0, root_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0.layout_height());
}

#[test]
fn static_position_containing_block_padding_and_border() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(400.0);
    root_child0.set_style_height(400.0);
    root_child0.set_style_padding(Edge::Top, 8.0);
    root_child0.set_style_padding(Edge::Right, 1.0);
    root_child0.set_style_padding(Edge::Bottom, 4.0);
    root_child0.set_style_padding(Edge::Left, 9.0);
    root_child0.set_style_border(Edge::Top, 5.0);
    root_child0.set_style_border(Edge::Right, 7.0);
    root_child0.set_style_border(Edge::Bottom, 4.0);
    root_child0.set_style_border(Edge::Left, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height_percent(61.0);
    root_child0_child0_child0.set_style_width_percent(41.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(400.0, root.layout_width());
    assert_float_eq!(400.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(400.0, root_child0.layout_width());
    assert_float_eq!(400.0, root_child0.layout_height());

    assert_float_eq!(11.0, root_child0_child0.layout_left());
    assert_float_eq!(13.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(160.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(239.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(400.0, root.layout_width());
    assert_float_eq!(400.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(400.0, root_child0.layout_width());
    assert_float_eq!(400.0, root_child0.layout_height());

    assert_float_eq!(292.0, root_child0_child0.layout_left());
    assert_float_eq!(13.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(-60.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(160.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(239.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_amalgamation() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(500.0);
    root_child0.set_style_height(500.0);
    root_child0.set_style_margin(Edge::Top, 5.0);
    root_child0.set_style_margin(Edge::Right, 9.0);
    root_child0.set_style_margin(Edge::Bottom, 1.0);
    root_child0.set_style_margin(Edge::Left, 4.0);
    root_child0.set_style_border(Edge::Top, 6.0);
    root_child0.set_style_border(Edge::Right, 7.0);
    root_child0.set_style_border(Edge::Bottom, 8.0);
    root_child0.set_style_border(Edge::Left, 5.0);
    root_child0.set_style_padding(Edge::Top, 9.0);
    root_child0.set_style_padding(Edge::Right, 11.0);
    root_child0.set_style_padding(Edge::Bottom, 13.0);
    root_child0.set_style_padding(Edge::Left, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(200.0);
    root_child0_child0.set_style_width(200.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_margin(Edge::Top, 6.0);
    root_child0_child0.set_style_margin(Edge::Right, 3.0);
    root_child0_child0.set_style_margin(Edge::Bottom, 9.0);
    root_child0_child0.set_style_margin(Edge::Left, 8.0);
    root_child0_child0.set_style_border(Edge::Top, 10.0);
    root_child0_child0.set_style_border(Edge::Right, 2.0);
    root_child0_child0.set_style_border(Edge::Bottom, 1.0);
    root_child0_child0.set_style_border(Edge::Left, 8.0);
    root_child0_child0.set_style_padding(Edge::Top, 7.0);
    root_child0_child0.set_style_padding(Edge::Right, 9.0);
    root_child0_child0.set_style_padding(Edge::Bottom, 4.0);
    root_child0_child0.set_style_padding(Edge::Left, 1.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height_percent(63.0);
    root_child0_child0_child0.set_style_width_percent(41.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_position(Edge::Left, 2.0);
    root_child0_child0_child0.set_style_position(Edge::Right, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(513.0, root.layout_width());
    assert_float_eq!(506.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(500.0, root_child0.layout_width());
    assert_float_eq!(500.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0.layout_height());

    assert_float_eq!(1.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(306.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(513.0, root.layout_width());
    assert_float_eq!(506.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(500.0, root_child0.layout_width());
    assert_float_eq!(500.0, root_child0.layout_height());

    assert_float_eq!(279.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0.layout_height());

    assert_float_eq!(-2.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(306.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_no_position_amalgamation() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(500.0);
    root_child0.set_style_height(500.0);
    root_child0.set_style_margin(Edge::Top, 5.0);
    root_child0.set_style_margin(Edge::Right, 9.0);
    root_child0.set_style_margin(Edge::Bottom, 1.0);
    root_child0.set_style_margin(Edge::Left, 4.0);
    root_child0.set_style_border(Edge::Top, 6.0);
    root_child0.set_style_border(Edge::Right, 7.0);
    root_child0.set_style_border(Edge::Bottom, 8.0);
    root_child0.set_style_border(Edge::Left, 5.0);
    root_child0.set_style_padding(Edge::Top, 9.0);
    root_child0.set_style_padding(Edge::Right, 11.0);
    root_child0.set_style_padding(Edge::Bottom, 13.0);
    root_child0.set_style_padding(Edge::Left, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(200.0);
    root_child0_child0.set_style_width(200.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_margin(Edge::Top, 6.0);
    root_child0_child0.set_style_margin(Edge::Right, 3.0);
    root_child0_child0.set_style_margin(Edge::Bottom, 9.0);
    root_child0_child0.set_style_margin(Edge::Left, 8.0);
    root_child0_child0.set_style_border(Edge::Top, 10.0);
    root_child0_child0.set_style_border(Edge::Right, 2.0);
    root_child0_child0.set_style_border(Edge::Bottom, 1.0);
    root_child0_child0.set_style_border(Edge::Left, 8.0);
    root_child0_child0.set_style_padding(Edge::Top, 7.0);
    root_child0_child0.set_style_padding(Edge::Right, 9.0);
    root_child0_child0.set_style_padding(Edge::Bottom, 4.0);
    root_child0_child0.set_style_padding(Edge::Left, 1.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height_percent(63.0);
    root_child0_child0_child0.set_style_width_percent(41.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(513.0, root.layout_width());
    assert_float_eq!(506.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(500.0, root_child0.layout_width());
    assert_float_eq!(500.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(306.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(513.0, root.layout_width());
    assert_float_eq!(506.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(500.0, root_child0.layout_width());
    assert_float_eq!(500.0, root_child0.layout_height());

    assert_float_eq!(279.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0.layout_height());

    assert_float_eq!(-15.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(306.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_zero_for_inset_amalgamation() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(500.0);
    root_child0.set_style_height(500.0);
    root_child0.set_style_margin(Edge::Top, 5.0);
    root_child0.set_style_margin(Edge::Right, 9.0);
    root_child0.set_style_margin(Edge::Bottom, 1.0);
    root_child0.set_style_margin(Edge::Left, 4.0);
    root_child0.set_style_border(Edge::Top, 6.0);
    root_child0.set_style_border(Edge::Right, 7.0);
    root_child0.set_style_border(Edge::Bottom, 8.0);
    root_child0.set_style_border(Edge::Left, 5.0);
    root_child0.set_style_padding(Edge::Top, 9.0);
    root_child0.set_style_padding(Edge::Right, 11.0);
    root_child0.set_style_padding(Edge::Bottom, 13.0);
    root_child0.set_style_padding(Edge::Left, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(200.0);
    root_child0_child0.set_style_width(200.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_margin(Edge::Top, 6.0);
    root_child0_child0.set_style_margin(Edge::Right, 3.0);
    root_child0_child0.set_style_margin(Edge::Bottom, 9.0);
    root_child0_child0.set_style_margin(Edge::Left, 8.0);
    root_child0_child0.set_style_border(Edge::Top, 10.0);
    root_child0_child0.set_style_border(Edge::Right, 2.0);
    root_child0_child0.set_style_border(Edge::Bottom, 1.0);
    root_child0_child0.set_style_border(Edge::Left, 8.0);
    root_child0_child0.set_style_padding(Edge::Top, 7.0);
    root_child0_child0.set_style_padding(Edge::Right, 9.0);
    root_child0_child0.set_style_padding(Edge::Bottom, 4.0);
    root_child0_child0.set_style_padding(Edge::Left, 1.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height_percent(63.0);
    root_child0_child0_child0.set_style_width_percent(41.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_position_percent(Edge::Left, 0.0);
    root_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(513.0, root.layout_width());
    assert_float_eq!(506.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(500.0, root_child0.layout_width());
    assert_float_eq!(500.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0.layout_height());

    assert_float_eq!(-1.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(306.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(513.0, root.layout_width());
    assert_float_eq!(506.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(500.0, root_child0.layout_width());
    assert_float_eq!(500.0, root_child0.layout_height());

    assert_float_eq!(279.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0.layout_height());

    assert_float_eq!(-265.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(306.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_start_inset_amalgamation() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(500.0);
    root_child0.set_style_height(500.0);
    root_child0.set_style_margin(Edge::Top, 5.0);
    root_child0.set_style_margin(Edge::Right, 9.0);
    root_child0.set_style_margin(Edge::Bottom, 1.0);
    root_child0.set_style_margin(Edge::Left, 4.0);
    root_child0.set_style_border(Edge::Top, 6.0);
    root_child0.set_style_border(Edge::Right, 7.0);
    root_child0.set_style_border(Edge::Bottom, 8.0);
    root_child0.set_style_border(Edge::Left, 5.0);
    root_child0.set_style_padding(Edge::Top, 9.0);
    root_child0.set_style_padding(Edge::Right, 11.0);
    root_child0.set_style_padding(Edge::Bottom, 13.0);
    root_child0.set_style_padding(Edge::Left, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(200.0);
    root_child0_child0.set_style_width(200.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_margin(Edge::Top, 6.0);
    root_child0_child0.set_style_margin(Edge::Right, 3.0);
    root_child0_child0.set_style_margin(Edge::Bottom, 9.0);
    root_child0_child0.set_style_margin(Edge::Left, 8.0);
    root_child0_child0.set_style_border(Edge::Top, 10.0);
    root_child0_child0.set_style_border(Edge::Right, 2.0);
    root_child0_child0.set_style_border(Edge::Bottom, 1.0);
    root_child0_child0.set_style_border(Edge::Left, 8.0);
    root_child0_child0.set_style_padding(Edge::Top, 7.0);
    root_child0_child0.set_style_padding(Edge::Right, 9.0);
    root_child0_child0.set_style_padding(Edge::Bottom, 4.0);
    root_child0_child0.set_style_padding(Edge::Left, 1.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height_percent(63.0);
    root_child0_child0_child0.set_style_width_percent(41.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_position(Edge::Start, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(513.0, root.layout_width());
    assert_float_eq!(506.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(500.0, root_child0.layout_width());
    assert_float_eq!(500.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0.layout_height());

    assert_float_eq!(11.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(306.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(513.0, root.layout_width());
    assert_float_eq!(506.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(500.0, root_child0.layout_width());
    assert_float_eq!(500.0, root_child0.layout_height());

    assert_float_eq!(279.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0.layout_height());

    assert_float_eq!(-2.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(306.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_end_inset_amalgamation() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(500.0);
    root_child0.set_style_height(500.0);
    root_child0.set_style_margin(Edge::Top, 5.0);
    root_child0.set_style_margin(Edge::Right, 9.0);
    root_child0.set_style_margin(Edge::Bottom, 1.0);
    root_child0.set_style_margin(Edge::Left, 4.0);
    root_child0.set_style_border(Edge::Top, 6.0);
    root_child0.set_style_border(Edge::Right, 7.0);
    root_child0.set_style_border(Edge::Bottom, 8.0);
    root_child0.set_style_border(Edge::Left, 5.0);
    root_child0.set_style_padding(Edge::Top, 9.0);
    root_child0.set_style_padding(Edge::Right, 11.0);
    root_child0.set_style_padding(Edge::Bottom, 13.0);
    root_child0.set_style_padding(Edge::Left, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(200.0);
    root_child0_child0.set_style_width(200.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_margin(Edge::Top, 6.0);
    root_child0_child0.set_style_margin(Edge::Right, 3.0);
    root_child0_child0.set_style_margin(Edge::Bottom, 9.0);
    root_child0_child0.set_style_margin(Edge::Left, 8.0);
    root_child0_child0.set_style_border(Edge::Top, 10.0);
    root_child0_child0.set_style_border(Edge::Right, 2.0);
    root_child0_child0.set_style_border(Edge::Bottom, 1.0);
    root_child0_child0.set_style_border(Edge::Left, 8.0);
    root_child0_child0.set_style_padding(Edge::Top, 7.0);
    root_child0_child0.set_style_padding(Edge::Right, 9.0);
    root_child0_child0.set_style_padding(Edge::Bottom, 4.0);
    root_child0_child0.set_style_padding(Edge::Left, 1.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height_percent(63.0);
    root_child0_child0_child0.set_style_width_percent(41.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_position(Edge::End, 4.0);
    root_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(513.0, root.layout_width());
    assert_float_eq!(506.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(500.0, root_child0.layout_width());
    assert_float_eq!(500.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0.layout_height());

    assert_float_eq!(270.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(306.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(513.0, root.layout_width());
    assert_float_eq!(506.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(500.0, root_child0.layout_width());
    assert_float_eq!(500.0, root_child0.layout_height());

    assert_float_eq!(279.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0.layout_height());

    assert_float_eq!(-261.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(306.0, root_child0_child0_child0.layout_height());
}

#[test]
fn static_position_row_reverse_amalgamation() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_margin(Edge::Top, 5.0);
    root_child0.set_style_margin(Edge::Right, 9.0);
    root_child0.set_style_margin(Edge::Bottom, 1.0);
    root_child0.set_style_margin(Edge::Left, 4.0);
    root_child0.set_style_border(Edge::Top, 6.0);
    root_child0.set_style_border(Edge::Right, 7.0);
    root_child0.set_style_border(Edge::Bottom, 8.0);
    root_child0.set_style_border(Edge::Left, 5.0);
    root_child0.set_style_padding(Edge::Top, 9.0);
    root_child0.set_style_padding(Edge::Right, 11.0);
    root_child0.set_style_padding(Edge::Bottom, 13.0);
    root_child0.set_style_padding(Edge::Left, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_margin(Edge::Top, 6.0);
    root_child0_child0.set_style_margin(Edge::Right, 3.0);
    root_child0_child0.set_style_margin(Edge::Bottom, 9.0);
    root_child0_child0.set_style_margin(Edge::Left, 8.0);
    root_child0_child0.set_style_border(Edge::Top, 10.0);
    root_child0_child0.set_style_border(Edge::Right, 2.0);
    root_child0_child0.set_style_border(Edge::Bottom, 1.0);
    root_child0_child0.set_style_border(Edge::Left, 8.0);
    root_child0_child0.set_style_padding(Edge::Top, 7.0);
    root_child0_child0.set_style_padding(Edge::Right, 9.0);
    root_child0_child0.set_style_padding(Edge::Bottom, 4.0);
    root_child0_child0.set_style_padding(Edge::Left, 1.0);
    root_child0_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_height_percent(12.0);
    root_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0_child0.set_style_width(100.0);
    root_child0_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child0.insert_child(&root_child0_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(69.0, root.layout_width());
    assert_float_eq!(79.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(56.0, root_child0.layout_width());
    assert_float_eq!(73.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(20.0, root_child0_child0.layout_width());
    assert_float_eq!(22.0, root_child0_child0.layout_height());

    assert_float_eq!(-128.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(133.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(23.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(69.0, root.layout_width());
    assert_float_eq!(79.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(56.0, root_child0.layout_width());
    assert_float_eq!(73.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(20.0, root_child0_child0.layout_width());
    assert_float_eq!(22.0, root_child0_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(133.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(23.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());
}

#[test]
fn static_position_column_reverse_amalgamation() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_margin(Edge::Top, 5.0);
    root_child0.set_style_margin(Edge::Right, 9.0);
    root_child0.set_style_margin(Edge::Bottom, 1.0);
    root_child0.set_style_margin(Edge::Left, 4.0);
    root_child0.set_style_border(Edge::Top, 6.0);
    root_child0.set_style_border(Edge::Right, 7.0);
    root_child0.set_style_border(Edge::Bottom, 8.0);
    root_child0.set_style_border(Edge::Left, 5.0);
    root_child0.set_style_padding(Edge::Top, 9.0);
    root_child0.set_style_padding(Edge::Right, 11.0);
    root_child0.set_style_padding(Edge::Bottom, 13.0);
    root_child0.set_style_padding(Edge::Left, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_margin(Edge::Top, 6.0);
    root_child0_child0.set_style_margin(Edge::Right, 3.0);
    root_child0_child0.set_style_margin(Edge::Bottom, 9.0);
    root_child0_child0.set_style_margin(Edge::Left, 8.0);
    root_child0_child0.set_style_border(Edge::Top, 10.0);
    root_child0_child0.set_style_border(Edge::Right, 2.0);
    root_child0_child0.set_style_border(Edge::Bottom, 1.0);
    root_child0_child0.set_style_border(Edge::Left, 8.0);
    root_child0_child0.set_style_padding(Edge::Top, 7.0);
    root_child0_child0.set_style_padding(Edge::Right, 9.0);
    root_child0_child0.set_style_padding(Edge::Bottom, 4.0);
    root_child0_child0.set_style_padding(Edge::Left, 1.0);
    root_child0_child0.set_style_flex_direction(FlexDirection::ColumnReverse);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_width_percent(21.0);
    root_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0_child0.set_style_width(100.0);
    root_child0_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child0.insert_child(&root_child0_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(69.0, root.layout_width());
    assert_float_eq!(79.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(56.0, root_child0.layout_width());
    assert_float_eq!(73.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(20.0, root_child0_child0.layout_width());
    assert_float_eq!(22.0, root_child0_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(-82.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(69.0, root.layout_width());
    assert_float_eq!(79.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(56.0, root_child0.layout_width());
    assert_float_eq!(73.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(20.0, root_child0_child0.layout_width());
    assert_float_eq!(22.0, root_child0_child0.layout_height());

    assert_float_eq!(-15.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(-82.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(-97.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());
}

#[test]
fn static_position_justify_flex_start_amalgamation() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_margin(Edge::Top, 5.0);
    root_child0.set_style_margin(Edge::Right, 9.0);
    root_child0.set_style_margin(Edge::Bottom, 1.0);
    root_child0.set_style_margin(Edge::Left, 4.0);
    root_child0.set_style_border(Edge::Top, 6.0);
    root_child0.set_style_border(Edge::Right, 7.0);
    root_child0.set_style_border(Edge::Bottom, 8.0);
    root_child0.set_style_border(Edge::Left, 5.0);
    root_child0.set_style_padding(Edge::Top, 9.0);
    root_child0.set_style_padding(Edge::Right, 11.0);
    root_child0.set_style_padding(Edge::Bottom, 13.0);
    root_child0.set_style_padding(Edge::Left, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_margin(Edge::Top, 6.0);
    root_child0_child0.set_style_margin(Edge::Right, 3.0);
    root_child0_child0.set_style_margin(Edge::Bottom, 9.0);
    root_child0_child0.set_style_margin(Edge::Left, 8.0);
    root_child0_child0.set_style_border(Edge::Top, 10.0);
    root_child0_child0.set_style_border(Edge::Right, 2.0);
    root_child0_child0.set_style_border(Edge::Bottom, 1.0);
    root_child0_child0.set_style_border(Edge::Left, 8.0);
    root_child0_child0.set_style_padding(Edge::Top, 7.0);
    root_child0_child0.set_style_padding(Edge::Right, 9.0);
    root_child0_child0.set_style_padding(Edge::Bottom, 4.0);
    root_child0_child0.set_style_padding(Edge::Left, 1.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_width_percent(21.0);
    root_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0_child0.set_style_width(100.0);
    root_child0_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child0.insert_child(&root_child0_child0_child0_child0, 0);

    let root_child0_child0_child1 = node_new(&config);
    root_child0_child0_child1.set_style_width_percent(10.0);
    root_child0_child0_child1.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child1.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child1.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child1.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child1.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child1.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child1.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child1.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child1.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child1.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child1.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child1.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child1, 1);

    let root_child0_child0_child1_child0 = node_new(&config);
    root_child0_child0_child1_child0.set_style_width(100.0);
    root_child0_child0_child1_child0.set_style_height(50.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child1.insert_child(&root_child0_child0_child1_child0, 0);

    let root_child0_child0_child2 = node_new(&config);
    root_child0_child0_child2.set_style_width_percent(10.0);
    root_child0_child0_child2.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child2.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child2.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child2.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child2.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child2.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child2.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child2.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child2.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child2.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child2.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child2.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child2, 2);

    let root_child0_child0_child2_child0 = node_new(&config);
    root_child0_child0_child2_child0.set_style_width(100.0);
    root_child0_child0_child2_child0.set_style_height(50.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child2.insert_child(&root_child0_child0_child2_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(215.0, root.layout_width());
    assert_float_eq!(301.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(202.0, root_child0.layout_width());
    assert_float_eq!(295.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(166.0, root_child0_child0.layout_width());
    assert_float_eq!(244.0, root_child0_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(40.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child1.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child1.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child1.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child1.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child1_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child1_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child2.layout_left());
    assert_float_eq!(140.0, root_child0_child0_child2.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child2.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child2.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child2_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child2_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(215.0, root.layout_width());
    assert_float_eq!(301.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(202.0, root_child0.layout_width());
    assert_float_eq!(295.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(166.0, root_child0_child0.layout_width());
    assert_float_eq!(244.0, root_child0_child0.layout_height());

    assert_float_eq!(111.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(40.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(-77.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());

    assert_float_eq!(131.0, root_child0_child0_child1.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child1.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child1.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child1.layout_height());

    assert_float_eq!(-97.0, root_child0_child0_child1_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child1_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child1_child0.layout_height());

    assert_float_eq!(131.0, root_child0_child0_child2.layout_left());
    assert_float_eq!(140.0, root_child0_child0_child2.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child2.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child2.layout_height());

    assert_float_eq!(-97.0, root_child0_child0_child2_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child2_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child2_child0.layout_height());
}

#[test]
fn static_position_justify_flex_start_position_set_amalgamation() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_margin(Edge::Top, 5.0);
    root_child0.set_style_margin(Edge::Right, 9.0);
    root_child0.set_style_margin(Edge::Bottom, 1.0);
    root_child0.set_style_margin(Edge::Left, 4.0);
    root_child0.set_style_border(Edge::Top, 6.0);
    root_child0.set_style_border(Edge::Right, 7.0);
    root_child0.set_style_border(Edge::Bottom, 8.0);
    root_child0.set_style_border(Edge::Left, 5.0);
    root_child0.set_style_padding(Edge::Top, 9.0);
    root_child0.set_style_padding(Edge::Right, 11.0);
    root_child0.set_style_padding(Edge::Bottom, 13.0);
    root_child0.set_style_padding(Edge::Left, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_margin(Edge::Top, 6.0);
    root_child0_child0.set_style_margin(Edge::Right, 3.0);
    root_child0_child0.set_style_margin(Edge::Bottom, 9.0);
    root_child0_child0.set_style_margin(Edge::Left, 8.0);
    root_child0_child0.set_style_border(Edge::Top, 10.0);
    root_child0_child0.set_style_border(Edge::Right, 2.0);
    root_child0_child0.set_style_border(Edge::Bottom, 1.0);
    root_child0_child0.set_style_border(Edge::Left, 8.0);
    root_child0_child0.set_style_padding(Edge::Top, 7.0);
    root_child0_child0.set_style_padding(Edge::Right, 9.0);
    root_child0_child0.set_style_padding(Edge::Bottom, 4.0);
    root_child0_child0.set_style_padding(Edge::Left, 1.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_width_percent(21.0);
    root_child0_child0_child0.set_style_position(Edge::Right, 30.0);
    root_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0_child0.set_style_width(100.0);
    root_child0_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child0.insert_child(&root_child0_child0_child0_child0, 0);

    let root_child0_child0_child1 = node_new(&config);
    root_child0_child0_child1.set_style_width_percent(10.0);
    root_child0_child0_child1.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child1.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child1.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child1.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child1.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child1.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child1.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child1.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child1.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child1.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child1.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child1.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child1, 1);

    let root_child0_child0_child1_child0 = node_new(&config);
    root_child0_child0_child1_child0.set_style_width(100.0);
    root_child0_child0_child1_child0.set_style_height(50.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child1.insert_child(&root_child0_child0_child1_child0, 0);

    let root_child0_child0_child2 = node_new(&config);
    root_child0_child0_child2.set_style_width_percent(10.0);
    root_child0_child0_child2.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child2.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child2.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child2.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child2.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child2.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child2.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child2.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child2.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child2.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child2.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child2.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child2, 2);

    let root_child0_child0_child2_child0 = node_new(&config);
    root_child0_child0_child2_child0.set_style_width(100.0);
    root_child0_child0_child2_child0.set_style_height(50.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child2.insert_child(&root_child0_child0_child2_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(215.0, root.layout_width());
    assert_float_eq!(301.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(202.0, root_child0.layout_width());
    assert_float_eq!(295.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(166.0, root_child0_child0.layout_width());
    assert_float_eq!(244.0, root_child0_child0.layout_height());

    assert_float_eq!(106.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(40.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child1.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child1.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child1.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child1.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child1_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child1_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child2.layout_left());
    assert_float_eq!(140.0, root_child0_child0_child2.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child2.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child2.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child2_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child2_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(215.0, root.layout_width());
    assert_float_eq!(301.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(202.0, root_child0.layout_width());
    assert_float_eq!(295.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(166.0, root_child0_child0.layout_width());
    assert_float_eq!(244.0, root_child0_child0.layout_height());

    assert_float_eq!(106.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(40.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(-77.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());

    assert_float_eq!(131.0, root_child0_child0_child1.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child1.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child1.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child1.layout_height());

    assert_float_eq!(-97.0, root_child0_child0_child1_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child1_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child1_child0.layout_height());

    assert_float_eq!(131.0, root_child0_child0_child2.layout_left());
    assert_float_eq!(140.0, root_child0_child0_child2.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child2.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child2.layout_height());

    assert_float_eq!(-97.0, root_child0_child0_child2_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child2_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child2_child0.layout_height());
}

#[test]
fn static_position_no_definite_size_amalgamation() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_margin(Edge::Top, 5.0);
    root_child0.set_style_margin(Edge::Right, 9.0);
    root_child0.set_style_margin(Edge::Bottom, 1.0);
    root_child0.set_style_margin(Edge::Left, 4.0);
    root_child0.set_style_border(Edge::Top, 6.0);
    root_child0.set_style_border(Edge::Right, 7.0);
    root_child0.set_style_border(Edge::Bottom, 8.0);
    root_child0.set_style_border(Edge::Left, 5.0);
    root_child0.set_style_padding(Edge::Top, 9.0);
    root_child0.set_style_padding(Edge::Right, 11.0);
    root_child0.set_style_padding(Edge::Bottom, 13.0);
    root_child0.set_style_padding(Edge::Left, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_margin(Edge::Top, 6.0);
    root_child0_child0.set_style_margin(Edge::Right, 3.0);
    root_child0_child0.set_style_margin(Edge::Bottom, 9.0);
    root_child0_child0.set_style_margin(Edge::Left, 8.0);
    root_child0_child0.set_style_border(Edge::Top, 10.0);
    root_child0_child0.set_style_border(Edge::Right, 2.0);
    root_child0_child0.set_style_border(Edge::Bottom, 1.0);
    root_child0_child0.set_style_border(Edge::Left, 8.0);
    root_child0_child0.set_style_padding(Edge::Top, 7.0);
    root_child0_child0.set_style_padding(Edge::Right, 9.0);
    root_child0_child0.set_style_padding(Edge::Bottom, 4.0);
    root_child0_child0.set_style_padding(Edge::Left, 1.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_position_percent(Edge::Left, 23.0);
    root_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0_child0.set_style_width(100.0);
    root_child0_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child0.insert_child(&root_child0_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(69.0, root.layout_width());
    assert_float_eq!(79.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(56.0, root_child0.layout_width());
    assert_float_eq!(73.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(20.0, root_child0_child0.layout_width());
    assert_float_eq!(22.0, root_child0_child0.layout_height());

    assert_float_eq!(9.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(133.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(69.0, root.layout_width());
    assert_float_eq!(79.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(56.0, root_child0.layout_width());
    assert_float_eq!(73.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(20.0, root_child0_child0.layout_width());
    assert_float_eq!(22.0, root_child0_child0.layout_height());

    assert_float_eq!(9.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(133.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());
}

#[test]
fn static_position_both_insets_set_amalgamation() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_margin(Edge::Top, 5.0);
    root_child0.set_style_margin(Edge::Right, 9.0);
    root_child0.set_style_margin(Edge::Bottom, 1.0);
    root_child0.set_style_margin(Edge::Left, 4.0);
    root_child0.set_style_border(Edge::Top, 6.0);
    root_child0.set_style_border(Edge::Right, 7.0);
    root_child0.set_style_border(Edge::Bottom, 8.0);
    root_child0.set_style_border(Edge::Left, 5.0);
    root_child0.set_style_padding(Edge::Top, 9.0);
    root_child0.set_style_padding(Edge::Right, 11.0);
    root_child0.set_style_padding(Edge::Bottom, 13.0);
    root_child0.set_style_padding(Edge::Left, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_margin(Edge::Top, 6.0);
    root_child0_child0.set_style_margin(Edge::Right, 3.0);
    root_child0_child0.set_style_margin(Edge::Bottom, 9.0);
    root_child0_child0.set_style_margin(Edge::Left, 8.0);
    root_child0_child0.set_style_border(Edge::Top, 10.0);
    root_child0_child0.set_style_border(Edge::Right, 2.0);
    root_child0_child0.set_style_border(Edge::Bottom, 1.0);
    root_child0_child0.set_style_border(Edge::Left, 8.0);
    root_child0_child0.set_style_padding(Edge::Top, 7.0);
    root_child0_child0.set_style_padding(Edge::Right, 9.0);
    root_child0_child0.set_style_padding(Edge::Bottom, 4.0);
    root_child0_child0.set_style_padding(Edge::Left, 1.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_position_percent(Edge::Left, 23.0);
    root_child0_child0_child0.set_style_position(Edge::Right, 13.0);
    root_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0_child0.set_style_width(100.0);
    root_child0_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child0.insert_child(&root_child0_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(69.0, root.layout_width());
    assert_float_eq!(79.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(56.0, root_child0.layout_width());
    assert_float_eq!(73.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(20.0, root_child0_child0.layout_width());
    assert_float_eq!(22.0, root_child0_child0.layout_height());

    assert_float_eq!(9.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(69.0, root.layout_width());
    assert_float_eq!(79.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(56.0, root_child0.layout_width());
    assert_float_eq!(73.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(20.0, root_child0_child0.layout_width());
    assert_float_eq!(22.0, root_child0_child0.layout_height());

    assert_float_eq!(-3.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(-97.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());
}

#[test]
fn static_position_justify_center_amalgamation() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_margin(Edge::Top, 5.0);
    root_child0.set_style_margin(Edge::Right, 9.0);
    root_child0.set_style_margin(Edge::Bottom, 1.0);
    root_child0.set_style_margin(Edge::Left, 4.0);
    root_child0.set_style_border(Edge::Top, 6.0);
    root_child0.set_style_border(Edge::Right, 7.0);
    root_child0.set_style_border(Edge::Bottom, 8.0);
    root_child0.set_style_border(Edge::Left, 5.0);
    root_child0.set_style_padding(Edge::Top, 9.0);
    root_child0.set_style_padding(Edge::Right, 11.0);
    root_child0.set_style_padding(Edge::Bottom, 13.0);
    root_child0.set_style_padding(Edge::Left, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_margin(Edge::Top, 6.0);
    root_child0_child0.set_style_margin(Edge::Right, 3.0);
    root_child0_child0.set_style_margin(Edge::Bottom, 9.0);
    root_child0_child0.set_style_margin(Edge::Left, 8.0);
    root_child0_child0.set_style_border(Edge::Top, 10.0);
    root_child0_child0.set_style_border(Edge::Right, 2.0);
    root_child0_child0.set_style_border(Edge::Bottom, 1.0);
    root_child0_child0.set_style_border(Edge::Left, 8.0);
    root_child0_child0.set_style_padding(Edge::Top, 7.0);
    root_child0_child0.set_style_padding(Edge::Right, 9.0);
    root_child0_child0.set_style_padding(Edge::Bottom, 4.0);
    root_child0_child0.set_style_padding(Edge::Left, 1.0);
    root_child0_child0.set_style_justify_content(Justify::Center);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_width_percent(21.0);
    root_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0_child0.set_style_width(100.0);
    root_child0_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child0.insert_child(&root_child0_child0_child0_child0, 0);

    let root_child0_child0_child1 = node_new(&config);
    root_child0_child0_child1.set_style_width_percent(10.0);
    root_child0_child0_child1.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child1.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child1.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child1.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child1.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child1.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child1.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child1.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child1.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child1.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child1.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child1.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child1, 1);

    let root_child0_child0_child1_child0 = node_new(&config);
    root_child0_child0_child1_child0.set_style_width(100.0);
    root_child0_child0_child1_child0.set_style_height(50.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child1.insert_child(&root_child0_child0_child1_child0, 0);

    let root_child0_child0_child2 = node_new(&config);
    root_child0_child0_child2.set_style_width_percent(10.0);
    root_child0_child0_child2.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child2.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child2.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child2.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child2.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child2.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child2.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child2.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child2.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child2.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child2.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child2.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child2, 2);

    let root_child0_child0_child2_child0 = node_new(&config);
    root_child0_child0_child2_child0.set_style_width(100.0);
    root_child0_child0_child2_child0.set_style_height(50.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child2.insert_child(&root_child0_child0_child2_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(215.0, root.layout_width());
    assert_float_eq!(301.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(202.0, root_child0.layout_width());
    assert_float_eq!(295.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(166.0, root_child0_child0.layout_width());
    assert_float_eq!(244.0, root_child0_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(85.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(40.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child1.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child1.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child1.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child1.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child1_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child1_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child2.layout_left());
    assert_float_eq!(140.0, root_child0_child0_child2.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child2.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child2.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child2_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child2_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(215.0, root.layout_width());
    assert_float_eq!(301.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(202.0, root_child0.layout_width());
    assert_float_eq!(295.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(166.0, root_child0_child0.layout_width());
    assert_float_eq!(244.0, root_child0_child0.layout_height());

    assert_float_eq!(111.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(85.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(40.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(-77.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());

    assert_float_eq!(131.0, root_child0_child0_child1.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child1.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child1.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child1.layout_height());

    assert_float_eq!(-97.0, root_child0_child0_child1_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child1_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child1_child0.layout_height());

    assert_float_eq!(131.0, root_child0_child0_child2.layout_left());
    assert_float_eq!(140.0, root_child0_child0_child2.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child2.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child2.layout_height());

    assert_float_eq!(-97.0, root_child0_child0_child2_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child2_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child2_child0.layout_height());
}

#[test]
fn static_position_justify_flex_end_amalgamation() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_margin(Edge::Top, 5.0);
    root_child0.set_style_margin(Edge::Right, 9.0);
    root_child0.set_style_margin(Edge::Bottom, 1.0);
    root_child0.set_style_margin(Edge::Left, 4.0);
    root_child0.set_style_border(Edge::Top, 6.0);
    root_child0.set_style_border(Edge::Right, 7.0);
    root_child0.set_style_border(Edge::Bottom, 8.0);
    root_child0.set_style_border(Edge::Left, 5.0);
    root_child0.set_style_padding(Edge::Top, 9.0);
    root_child0.set_style_padding(Edge::Right, 11.0);
    root_child0.set_style_padding(Edge::Bottom, 13.0);
    root_child0.set_style_padding(Edge::Left, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_margin(Edge::Top, 6.0);
    root_child0_child0.set_style_margin(Edge::Right, 3.0);
    root_child0_child0.set_style_margin(Edge::Bottom, 9.0);
    root_child0_child0.set_style_margin(Edge::Left, 8.0);
    root_child0_child0.set_style_border(Edge::Top, 10.0);
    root_child0_child0.set_style_border(Edge::Right, 2.0);
    root_child0_child0.set_style_border(Edge::Bottom, 1.0);
    root_child0_child0.set_style_border(Edge::Left, 8.0);
    root_child0_child0.set_style_padding(Edge::Top, 7.0);
    root_child0_child0.set_style_padding(Edge::Right, 9.0);
    root_child0_child0.set_style_padding(Edge::Bottom, 4.0);
    root_child0_child0.set_style_padding(Edge::Left, 1.0);
    root_child0_child0.set_style_justify_content(Justify::FlexEnd);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_width_percent(21.0);
    root_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0_child0.set_style_width(100.0);
    root_child0_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child0.insert_child(&root_child0_child0_child0_child0, 0);

    let root_child0_child0_child1 = node_new(&config);
    root_child0_child0_child1.set_style_width_percent(10.0);
    root_child0_child0_child1.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child1.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child1.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child1.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child1.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child1.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child1.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child1.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child1.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child1.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child1.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child1.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child1, 1);

    let root_child0_child0_child1_child0 = node_new(&config);
    root_child0_child0_child1_child0.set_style_width(100.0);
    root_child0_child0_child1_child0.set_style_height(50.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child1.insert_child(&root_child0_child0_child1_child0, 0);

    let root_child0_child0_child2 = node_new(&config);
    root_child0_child0_child2.set_style_width_percent(10.0);
    root_child0_child0_child2.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child2.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child2.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child2.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child2.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child2.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child2.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child2.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child2.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child2.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child2.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child2.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child2, 2);

    let root_child0_child0_child2_child0 = node_new(&config);
    root_child0_child0_child2_child0.set_style_width(100.0);
    root_child0_child0_child2_child0.set_style_height(50.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child2.insert_child(&root_child0_child0_child2_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(215.0, root.layout_width());
    assert_float_eq!(301.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(202.0, root_child0.layout_width());
    assert_float_eq!(295.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(166.0, root_child0_child0.layout_width());
    assert_float_eq!(244.0, root_child0_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(140.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(40.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child1.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child1.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child1.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child1.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child1_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child1_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child2.layout_left());
    assert_float_eq!(140.0, root_child0_child0_child2.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child2.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child2.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child2_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child2_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(215.0, root.layout_width());
    assert_float_eq!(301.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(202.0, root_child0.layout_width());
    assert_float_eq!(295.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(166.0, root_child0_child0.layout_width());
    assert_float_eq!(244.0, root_child0_child0.layout_height());

    assert_float_eq!(111.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(140.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(40.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(-77.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());

    assert_float_eq!(131.0, root_child0_child0_child1.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child1.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child1.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child1.layout_height());

    assert_float_eq!(-97.0, root_child0_child0_child1_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child1_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child1_child0.layout_height());

    assert_float_eq!(131.0, root_child0_child0_child2.layout_left());
    assert_float_eq!(140.0, root_child0_child0_child2.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child2.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child2.layout_height());

    assert_float_eq!(-97.0, root_child0_child0_child2_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child2_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child2_child0.layout_height());
}

#[test]
fn static_position_align_flex_start_amalgamation() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_margin(Edge::Top, 5.0);
    root_child0.set_style_margin(Edge::Right, 9.0);
    root_child0.set_style_margin(Edge::Bottom, 1.0);
    root_child0.set_style_margin(Edge::Left, 4.0);
    root_child0.set_style_border(Edge::Top, 6.0);
    root_child0.set_style_border(Edge::Right, 7.0);
    root_child0.set_style_border(Edge::Bottom, 8.0);
    root_child0.set_style_border(Edge::Left, 5.0);
    root_child0.set_style_padding(Edge::Top, 9.0);
    root_child0.set_style_padding(Edge::Right, 11.0);
    root_child0.set_style_padding(Edge::Bottom, 13.0);
    root_child0.set_style_padding(Edge::Left, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_margin(Edge::Top, 6.0);
    root_child0_child0.set_style_margin(Edge::Right, 3.0);
    root_child0_child0.set_style_margin(Edge::Bottom, 9.0);
    root_child0_child0.set_style_margin(Edge::Left, 8.0);
    root_child0_child0.set_style_border(Edge::Top, 10.0);
    root_child0_child0.set_style_border(Edge::Right, 2.0);
    root_child0_child0.set_style_border(Edge::Bottom, 1.0);
    root_child0_child0.set_style_border(Edge::Left, 8.0);
    root_child0_child0.set_style_padding(Edge::Top, 7.0);
    root_child0_child0.set_style_padding(Edge::Right, 9.0);
    root_child0_child0.set_style_padding(Edge::Bottom, 4.0);
    root_child0_child0.set_style_padding(Edge::Left, 1.0);
    root_child0_child0.set_style_align_items(Align::FlexStart);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_width_percent(21.0);
    root_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0_child0.set_style_width(100.0);
    root_child0_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child0.insert_child(&root_child0_child0_child0_child0, 0);

    let root_child0_child0_child1 = node_new(&config);
    root_child0_child0_child1.set_style_width_percent(10.0);
    root_child0_child0_child1.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child1.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child1.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child1.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child1.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child1.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child1.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child1.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child1.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child1.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child1.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child1.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child1, 1);

    let root_child0_child0_child1_child0 = node_new(&config);
    root_child0_child0_child1_child0.set_style_width(100.0);
    root_child0_child0_child1_child0.set_style_height(50.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child1.insert_child(&root_child0_child0_child1_child0, 0);

    let root_child0_child0_child2 = node_new(&config);
    root_child0_child0_child2.set_style_width_percent(10.0);
    root_child0_child0_child2.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child2.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child2.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child2.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child2.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child2.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child2.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child2.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child2.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child2.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child2.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child2.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child2, 2);

    let root_child0_child0_child2_child0 = node_new(&config);
    root_child0_child0_child2_child0.set_style_width(100.0);
    root_child0_child0_child2_child0.set_style_height(50.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child2.insert_child(&root_child0_child0_child2_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(215.0, root.layout_width());
    assert_float_eq!(301.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(202.0, root_child0.layout_width());
    assert_float_eq!(295.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(166.0, root_child0_child0.layout_width());
    assert_float_eq!(244.0, root_child0_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(40.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child1.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child1.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child1.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child1.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child1_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child1_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child2.layout_left());
    assert_float_eq!(140.0, root_child0_child0_child2.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child2.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child2.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child2_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child2_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(215.0, root.layout_width());
    assert_float_eq!(301.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(202.0, root_child0.layout_width());
    assert_float_eq!(295.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(166.0, root_child0_child0.layout_width());
    assert_float_eq!(244.0, root_child0_child0.layout_height());

    assert_float_eq!(111.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(40.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(-77.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());

    assert_float_eq!(131.0, root_child0_child0_child1.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child1.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child1.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child1.layout_height());

    assert_float_eq!(-97.0, root_child0_child0_child1_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child1_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child1_child0.layout_height());

    assert_float_eq!(131.0, root_child0_child0_child2.layout_left());
    assert_float_eq!(140.0, root_child0_child0_child2.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child2.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child2.layout_height());

    assert_float_eq!(-97.0, root_child0_child0_child2_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child2_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child2_child0.layout_height());
}

#[test]
fn static_position_align_center_amalgamation() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_margin(Edge::Top, 5.0);
    root_child0.set_style_margin(Edge::Right, 9.0);
    root_child0.set_style_margin(Edge::Bottom, 1.0);
    root_child0.set_style_margin(Edge::Left, 4.0);
    root_child0.set_style_border(Edge::Top, 6.0);
    root_child0.set_style_border(Edge::Right, 7.0);
    root_child0.set_style_border(Edge::Bottom, 8.0);
    root_child0.set_style_border(Edge::Left, 5.0);
    root_child0.set_style_padding(Edge::Top, 9.0);
    root_child0.set_style_padding(Edge::Right, 11.0);
    root_child0.set_style_padding(Edge::Bottom, 13.0);
    root_child0.set_style_padding(Edge::Left, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_margin(Edge::Top, 6.0);
    root_child0_child0.set_style_margin(Edge::Right, 3.0);
    root_child0_child0.set_style_margin(Edge::Bottom, 9.0);
    root_child0_child0.set_style_margin(Edge::Left, 8.0);
    root_child0_child0.set_style_border(Edge::Top, 10.0);
    root_child0_child0.set_style_border(Edge::Right, 2.0);
    root_child0_child0.set_style_border(Edge::Bottom, 1.0);
    root_child0_child0.set_style_border(Edge::Left, 8.0);
    root_child0_child0.set_style_padding(Edge::Top, 7.0);
    root_child0_child0.set_style_padding(Edge::Right, 9.0);
    root_child0_child0.set_style_padding(Edge::Bottom, 4.0);
    root_child0_child0.set_style_padding(Edge::Left, 1.0);
    root_child0_child0.set_style_align_items(Align::Center);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_width_percent(21.0);
    root_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0_child0.set_style_width(100.0);
    root_child0_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child0.insert_child(&root_child0_child0_child0_child0, 0);

    let root_child0_child0_child1 = node_new(&config);
    root_child0_child0_child1.set_style_width_percent(10.0);
    root_child0_child0_child1.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child1.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child1.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child1.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child1.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child1.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child1.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child1.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child1.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child1.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child1.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child1.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child1, 1);

    let root_child0_child0_child1_child0 = node_new(&config);
    root_child0_child0_child1_child0.set_style_width(100.0);
    root_child0_child0_child1_child0.set_style_height(50.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child1.insert_child(&root_child0_child0_child1_child0, 0);

    let root_child0_child0_child2 = node_new(&config);
    root_child0_child0_child2.set_style_width_percent(10.0);
    root_child0_child0_child2.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child2.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child2.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child2.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child2.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child2.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child2.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child2.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child2.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child2.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child2.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child2.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child2, 2);

    let root_child0_child0_child2_child0 = node_new(&config);
    root_child0_child0_child2_child0.set_style_width(100.0);
    root_child0_child0_child2_child0.set_style_height(50.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child2.insert_child(&root_child0_child0_child2_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(215.0, root.layout_width());
    assert_float_eq!(301.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(202.0, root_child0.layout_width());
    assert_float_eq!(295.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(166.0, root_child0_child0.layout_width());
    assert_float_eq!(244.0, root_child0_child0.layout_height());

    assert_float_eq!(65.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(39.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());

    assert_float_eq!(75.0, root_child0_child0_child1.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child1.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child1.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child1.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child1_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child1_child0.layout_height());

    assert_float_eq!(75.0, root_child0_child0_child2.layout_left());
    assert_float_eq!(140.0, root_child0_child0_child2.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child2.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child2.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child2_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child2_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(215.0, root.layout_width());
    assert_float_eq!(301.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(202.0, root_child0.layout_width());
    assert_float_eq!(295.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(166.0, root_child0_child0.layout_width());
    assert_float_eq!(244.0, root_child0_child0.layout_height());

    assert_float_eq!(65.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(39.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(-77.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());

    assert_float_eq!(75.0, root_child0_child0_child1.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child1.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child1.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child1.layout_height());

    assert_float_eq!(-97.0, root_child0_child0_child1_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child1_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child1_child0.layout_height());

    assert_float_eq!(75.0, root_child0_child0_child2.layout_left());
    assert_float_eq!(140.0, root_child0_child0_child2.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child2.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child2.layout_height());

    assert_float_eq!(-97.0, root_child0_child0_child2_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child2_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child2_child0.layout_height());
}

#[test]
fn static_position_align_flex_end_amalgamation() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_margin(Edge::Top, 5.0);
    root_child0.set_style_margin(Edge::Right, 9.0);
    root_child0.set_style_margin(Edge::Bottom, 1.0);
    root_child0.set_style_margin(Edge::Left, 4.0);
    root_child0.set_style_border(Edge::Top, 6.0);
    root_child0.set_style_border(Edge::Right, 7.0);
    root_child0.set_style_border(Edge::Bottom, 8.0);
    root_child0.set_style_border(Edge::Left, 5.0);
    root_child0.set_style_padding(Edge::Top, 9.0);
    root_child0.set_style_padding(Edge::Right, 11.0);
    root_child0.set_style_padding(Edge::Bottom, 13.0);
    root_child0.set_style_padding(Edge::Left, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_margin(Edge::Top, 6.0);
    root_child0_child0.set_style_margin(Edge::Right, 3.0);
    root_child0_child0.set_style_margin(Edge::Bottom, 9.0);
    root_child0_child0.set_style_margin(Edge::Left, 8.0);
    root_child0_child0.set_style_border(Edge::Top, 10.0);
    root_child0_child0.set_style_border(Edge::Right, 2.0);
    root_child0_child0.set_style_border(Edge::Bottom, 1.0);
    root_child0_child0.set_style_border(Edge::Left, 8.0);
    root_child0_child0.set_style_padding(Edge::Top, 7.0);
    root_child0_child0.set_style_padding(Edge::Right, 9.0);
    root_child0_child0.set_style_padding(Edge::Bottom, 4.0);
    root_child0_child0.set_style_padding(Edge::Left, 1.0);
    root_child0_child0.set_style_align_items(Align::FlexEnd);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_width_percent(21.0);
    root_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0_child0.set_style_width(100.0);
    root_child0_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child0.insert_child(&root_child0_child0_child0_child0, 0);

    let root_child0_child0_child1 = node_new(&config);
    root_child0_child0_child1.set_style_width_percent(10.0);
    root_child0_child0_child1.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child1.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child1.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child1.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child1.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child1.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child1.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child1.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child1.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child1.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child1.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child1.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child1, 1);

    let root_child0_child0_child1_child0 = node_new(&config);
    root_child0_child0_child1_child0.set_style_width(100.0);
    root_child0_child0_child1_child0.set_style_height(50.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child1_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child1_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child1.insert_child(&root_child0_child0_child1_child0, 0);

    let root_child0_child0_child2 = node_new(&config);
    root_child0_child0_child2.set_style_width_percent(10.0);
    root_child0_child0_child2.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child2.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child2.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child2.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child2.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child2.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child2.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child2.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child2.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child2.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child2.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child2.set_style_padding(Edge::Left, 5.0);
    root_child0_child0.insert_child(&root_child0_child0_child2, 2);

    let root_child0_child0_child2_child0 = node_new(&config);
    root_child0_child0_child2_child0.set_style_width(100.0);
    root_child0_child0_child2_child0.set_style_height(50.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child2_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child2_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child2_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child2.insert_child(&root_child0_child0_child2_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(215.0, root.layout_width());
    assert_float_eq!(301.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(202.0, root_child0.layout_width());
    assert_float_eq!(295.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(166.0, root_child0_child0.layout_width());
    assert_float_eq!(244.0, root_child0_child0.layout_height());

    assert_float_eq!(111.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(40.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());

    assert_float_eq!(131.0, root_child0_child0_child1.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child1.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child1.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child1.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child1_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child1_child0.layout_height());

    assert_float_eq!(131.0, root_child0_child0_child2.layout_left());
    assert_float_eq!(140.0, root_child0_child0_child2.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child2.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child2.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child2_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child2_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(215.0, root.layout_width());
    assert_float_eq!(301.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(202.0, root_child0.layout_width());
    assert_float_eq!(295.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(166.0, root_child0_child0.layout_width());
    assert_float_eq!(244.0, root_child0_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(40.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(-77.0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child1.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child1.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child1.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child1.layout_height());

    assert_float_eq!(-97.0, root_child0_child0_child1_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child1_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child1_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child1_child0.layout_height());

    assert_float_eq!(18.0, root_child0_child0_child2.layout_left());
    assert_float_eq!(140.0, root_child0_child0_child2.layout_top());
    assert_float_eq!(20.0, root_child0_child0_child2.layout_width());
    assert_float_eq!(92.0, root_child0_child0_child2.layout_height());

    assert_float_eq!(-97.0, root_child0_child0_child2_child0.layout_left());
    assert_float_eq!(16.0, root_child0_child0_child2_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0_child2_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child2_child0.layout_height());
}

#[test]
fn static_position_static_root() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_height(200.0);
    root.set_style_width(100.0);
    root.set_style_position_type(PositionType::Static);
    root.set_style_padding(Edge::Top, 1.0);
    root.set_style_padding(Edge::Right, 11.0);
    root.set_style_padding(Edge::Bottom, 4.0);
    root.set_style_padding(Edge::Left, 6.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height_percent(50.0);
    root_child0.set_style_width_percent(50.0);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_border(Edge::Top, 3.0);
    root_child0.set_style_border(Edge::Right, 2.0);
    root_child0.set_style_border(Edge::Bottom, 1.0);
    root_child0.set_style_border(Edge::Left, 4.0);
    root_child0.set_style_padding(Edge::Top, 7.0);
    root_child0.set_style_padding(Edge::Right, 5.0);
    root_child0.set_style_padding(Edge::Bottom, 4.0);
    root_child0.set_style_padding(Edge::Left, 3.0);
    root_child0.set_style_margin(Edge::Top, 11.0);
    root_child0.set_style_margin(Edge::Right, 15.0);
    root_child0.set_style_margin(Edge::Bottom, 1.0);
    root_child0.set_style_margin(Edge::Left, 12.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(18.0, root_child0.layout_left());
    assert_float_eq!(12.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(100.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(24.0, root_child0.layout_left());
    assert_float_eq!(12.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(100.0, root_child0.layout_height());
}

#[test]
fn static_position_absolute_child_multiple() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(400.0);
    root_child0.set_style_height(400.0);
    root_child0.set_style_padding(Edge::All, 100.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0_child0.set_style_width_percent(10.0);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_height(100.0);
    root_child0_child1.set_style_width(100.0);
    root_child0_child1.set_style_position_type(PositionType::Static);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child1_child0 = node_new(&config);
    root_child0_child1_child0.set_style_height(50.0);
    root_child0_child1_child0.set_style_width_percent(50.0);
    root_child0_child1_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child1.insert_child(&root_child0_child1_child0, 0);

    let root_child0_child1_child1 = node_new(&config);
    root_child0_child1_child1.set_style_height(50.0);
    root_child0_child1_child1.set_style_width_percent(50.0);
    root_child0_child1_child1.set_style_position_type(PositionType::Absolute);
    root_child0_child1.insert_child(&root_child0_child1_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_height(50.0);
    root_child0_child2.set_style_width(25.0);
    root_child0_child2.set_style_position_type(PositionType::Absolute);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(400.0, root.layout_width());
    assert_float_eq!(400.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(400.0, root_child0.layout_width());
    assert_float_eq!(400.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(40.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child1.layout_left());
    assert_float_eq!(200.0, root_child0_child1.layout_top());
    assert_float_eq!(100.0, root_child0_child1.layout_width());
    assert_float_eq!(100.0, root_child0_child1.layout_height());

    assert_float_eq!(0.0, root_child0_child1_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child1_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child1_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child1_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child1_child1.layout_left());
    assert_float_eq!(0.0, root_child0_child1_child1.layout_top());
    assert_float_eq!(200.0, root_child0_child1_child1.layout_width());
    assert_float_eq!(50.0, root_child0_child1_child1.layout_height());

    assert_float_eq!(100.0, root_child0_child2.layout_left());
    assert_float_eq!(100.0, root_child0_child2.layout_top());
    assert_float_eq!(25.0, root_child0_child2.layout_width());
    assert_float_eq!(50.0, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(400.0, root.layout_width());
    assert_float_eq!(400.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(400.0, root_child0.layout_width());
    assert_float_eq!(400.0, root_child0.layout_height());

    assert_float_eq!(200.0, root_child0_child0.layout_left());
    assert_float_eq!(100.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    assert_float_eq!(60.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(40.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    assert_float_eq!(200.0, root_child0_child1.layout_left());
    assert_float_eq!(200.0, root_child0_child1.layout_top());
    assert_float_eq!(100.0, root_child0_child1.layout_width());
    assert_float_eq!(100.0, root_child0_child1.layout_height());

    assert_float_eq!(-100.0, root_child0_child1_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child1_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child1_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child1_child0.layout_height());

    assert_float_eq!(-100.0, root_child0_child1_child1.layout_left());
    assert_float_eq!(0.0, root_child0_child1_child1.layout_top());
    assert_float_eq!(200.0, root_child0_child1_child1.layout_width());
    assert_float_eq!(50.0, root_child0_child1_child1.layout_height());

    assert_float_eq!(275.0, root_child0_child2.layout_left());
    assert_float_eq!(100.0, root_child0_child2.layout_top());
    assert_float_eq!(25.0, root_child0_child2.layout_width());
    assert_float_eq!(50.0, root_child0_child2.layout_height());
}
