//! Ported from `tests/generated/YGPercentageTest.cpp` (upstream, generated).

#[macro_use]
mod common;

use yoga::{
    Align, ConfigRef, Direction, Edge, FlexDirection, Justify,
    NodeRef, PositionType, YG_UNDEFINED,
};

fn config_new() -> ConfigRef { yoga::config::new_config() }
fn node_new(cfg: &ConfigRef) -> NodeRef { NodeRef::with_config(cfg.clone()) }


#[test]
fn percentage_width_height() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_width_percent(30.0);
    root_child0.set_style_height_percent(30.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(60, root_child0.layout_width());
    assert_float_eq!(60, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(140, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(60, root_child0.layout_width());
    assert_float_eq!(60, root_child0.layout_height());
}

#[test]
fn percentage_position_left_top() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(400.0);
    root.set_style_height(400.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_width_percent(45.0);
    root_child0.set_style_height_percent(55.0);
    root_child0.set_style_position_percent(Edge::Left, 10.0);
    root_child0.set_style_position_percent(Edge::Top, 20.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(400, root.layout_width());
    assert_float_eq!(400, root.layout_height());

    assert_float_eq!(40, root_child0.layout_left());
    assert_float_eq!(80, root_child0.layout_top());
    assert_float_eq!(180, root_child0.layout_width());
    assert_float_eq!(220, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(400, root.layout_width());
    assert_float_eq!(400, root.layout_height());

    assert_float_eq!(260, root_child0.layout_left());
    assert_float_eq!(80, root_child0.layout_top());
    assert_float_eq!(180, root_child0.layout_width());
    assert_float_eq!(220, root_child0.layout_height());
}

#[test]
fn percentage_position_bottom_right() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(500.0);
    root.set_style_height(500.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_width_percent(55.0);
    root_child0.set_style_height_percent(15.0);
    root_child0.set_style_position_percent(Edge::Bottom, 10.0);
    root_child0.set_style_position_percent(Edge::Right, 20.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(-100, root_child0.layout_left());
    assert_float_eq!(-50, root_child0.layout_top());
    assert_float_eq!(275, root_child0.layout_width());
    assert_float_eq!(75, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(125, root_child0.layout_left());
    assert_float_eq!(-50, root_child0.layout_top());
    assert_float_eq!(275, root_child0.layout_width());
    assert_float_eq!(75, root_child0.layout_height());
}

#[test]
fn percentage_flex_basis() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_basis_percent(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_flex_basis_percent(25.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(125, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(125, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(75, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(75, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(125, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(75, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());
}

#[test]
fn percentage_flex_basis_cross() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_basis_percent(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_flex_basis_percent(25.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(125, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(125, root_child1.layout_top());
    assert_float_eq!(200, root_child1.layout_width());
    assert_float_eq!(75, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(125, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(125, root_child1.layout_top());
    assert_float_eq!(200, root_child1.layout_width());
    assert_float_eq!(75, root_child1.layout_height());
}

#[test]
fn percentage_flex_basis_cross_min_height() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_min_height_percent(60.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(2.0);
    root_child1.set_style_min_height_percent(10.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(120, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(120, root_child1.layout_top());
    assert_float_eq!(200, root_child1.layout_width());
    assert_float_eq!(80, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(120, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(120, root_child1.layout_top());
    assert_float_eq!(200, root_child1.layout_width());
    assert_float_eq!(80, root_child1.layout_height());
}

#[test]
fn percentage_flex_basis_main_max_height() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_basis_percent(10.0);
    root_child0.set_style_max_height_percent(60.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(4.0);
    root_child1.set_style_flex_basis_percent(10.0);
    root_child1.set_style_max_height_percent(20.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(52, root_child0.layout_width());
    assert_float_eq!(120, root_child0.layout_height());

    assert_float_eq!(52, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(148, root_child1.layout_width());
    assert_float_eq!(40, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(148, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(52, root_child0.layout_width());
    assert_float_eq!(120, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(148, root_child1.layout_width());
    assert_float_eq!(40, root_child1.layout_height());
}

#[test]
fn percentage_flex_basis_cross_max_height() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_basis_percent(10.0);
    root_child0.set_style_max_height_percent(60.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(4.0);
    root_child1.set_style_flex_basis_percent(10.0);
    root_child1.set_style_max_height_percent(20.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(120, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(120, root_child1.layout_top());
    assert_float_eq!(200, root_child1.layout_width());
    assert_float_eq!(40, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(120, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(120, root_child1.layout_top());
    assert_float_eq!(200, root_child1.layout_width());
    assert_float_eq!(40, root_child1.layout_height());
}

#[test]
fn percentage_flex_basis_main_max_width() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_basis_percent(15.0);
    root_child0.set_style_max_width_percent(60.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(4.0);
    root_child1.set_style_flex_basis_percent(10.0);
    root_child1.set_style_max_width_percent(20.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(120, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(120, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(80, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(120, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());
}

#[test]
fn percentage_flex_basis_cross_max_width() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_basis_percent(10.0);
    root_child0.set_style_max_width_percent(60.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(4.0);
    root_child1.set_style_flex_basis_percent(15.0);
    root_child1.set_style_max_width_percent(20.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(120, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(150, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(80, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(120, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(160, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(40, root_child1.layout_width());
    assert_float_eq!(150, root_child1.layout_height());
}

#[test]
fn percentage_flex_basis_main_min_width() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_basis_percent(15.0);
    root_child0.set_style_min_width_percent(60.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(4.0);
    root_child1.set_style_flex_basis_percent(10.0);
    root_child1.set_style_min_width_percent(20.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(120, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(120, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(80, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(80, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(120, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(80, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());
}

#[test]
fn percentage_flex_basis_cross_min_width() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_basis_percent(10.0);
    root_child0.set_style_min_width_percent(60.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(4.0);
    root_child1.set_style_flex_basis_percent(15.0);
    root_child1.set_style_min_width_percent(20.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(200, root_child1.layout_width());
    assert_float_eq!(150, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(200, root_child1.layout_width());
    assert_float_eq!(150, root_child1.layout_height());
}

#[test]
fn percentage_multiple_nested_with_padding_margin_and_percentage_values() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_basis_percent(10.0);
    root_child0.set_style_min_width_percent(60.0);
    root_child0.set_style_margin(Edge::All, 5.0);
    root_child0.set_style_padding(Edge::All, 3.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width_percent(50.0);
    root_child0_child0.set_style_margin(Edge::All, 5.0);
    root_child0_child0.set_style_padding_percent(Edge::All, 3.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_width_percent(45.0);
    root_child0_child0_child0.set_style_margin_percent(Edge::All, 5.0);
    root_child0_child0_child0.set_style_padding(Edge::All, 3.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(4.0);
    root_child1.set_style_flex_basis_percent(15.0);
    root_child1.set_style_min_width_percent(20.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(5, root_child0.layout_left());
    assert_float_eq!(5, root_child0.layout_top());
    assert_float_eq!(190, root_child0.layout_width());
    assert_float_eq!(48, root_child0.layout_height());

    assert_float_eq!(8, root_child0_child0.layout_left());
    assert_float_eq!(8, root_child0_child0.layout_top());
    assert_float_eq!(92, root_child0_child0.layout_width());
    assert_float_eq!(25, root_child0_child0.layout_height());

    assert_float_eq!(10, root_child0_child0_child0.layout_left());
    assert_float_eq!(10, root_child0_child0_child0.layout_top());
    assert_float_eq!(36, root_child0_child0_child0.layout_width());
    assert_float_eq!(6, root_child0_child0_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(58, root_child1.layout_top());
    assert_float_eq!(200, root_child1.layout_width());
    assert_float_eq!(142, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(5, root_child0.layout_left());
    assert_float_eq!(5, root_child0.layout_top());
    assert_float_eq!(190, root_child0.layout_width());
    assert_float_eq!(48, root_child0.layout_height());

    assert_float_eq!(90, root_child0_child0.layout_left());
    assert_float_eq!(8, root_child0_child0.layout_top());
    assert_float_eq!(92, root_child0_child0.layout_width());
    assert_float_eq!(25, root_child0_child0.layout_height());

    assert_float_eq!(46, root_child0_child0_child0.layout_left());
    assert_float_eq!(10, root_child0_child0_child0.layout_top());
    assert_float_eq!(36, root_child0_child0_child0.layout_width());
    assert_float_eq!(6, root_child0_child0_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(58, root_child1.layout_top());
    assert_float_eq!(200, root_child1.layout_width());
    assert_float_eq!(142, root_child1.layout_height());
}

#[test]
fn percentage_margin_should_calculate_based_only_on_width() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_margin_percent(Edge::All, 10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0.insert_child(&root_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(20, root_child0.layout_left());
    assert_float_eq!(20, root_child0.layout_top());
    assert_float_eq!(160, root_child0.layout_width());
    assert_float_eq!(60, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(20, root_child0.layout_left());
    assert_float_eq!(20, root_child0.layout_top());
    assert_float_eq!(160, root_child0.layout_width());
    assert_float_eq!(60, root_child0.layout_height());

    assert_float_eq!(150, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());
}

#[test]
fn percentage_padding_should_calculate_based_only_on_width() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_padding_percent(Edge::All, 10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(10.0);
    root_child0.insert_child(&root_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(20, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(170, root_child0_child0.layout_left());
    assert_float_eq!(20, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());
}

#[test]
fn percentage_absolute_position() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_position_percent(Edge::Top, 10.0);
    root_child0.set_style_position_percent(Edge::Left, 30.0);
    root_child0.set_style_width(10.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());
}

#[test]
fn percentage_width_height_undefined_parent_size() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width_percent(50.0);
    root_child0.set_style_height_percent(50.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(0, root.layout_width());
    assert_float_eq!(0, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(0, root.layout_width());
    assert_float_eq!(0, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());
}

#[test]
fn percent_within_flex_grow() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(350.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(100.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(1.0);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = node_new(&config);
    root_child1_child0.set_style_width_percent(100.0);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(100.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(350, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(100, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(150, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(150, root_child1_child0.layout_width());
    assert_float_eq!(0, root_child1_child0.layout_height());

    assert_float_eq!(250, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(350, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(250, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(100, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(150, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(150, root_child1_child0.layout_width());
    assert_float_eq!(0, root_child1_child0.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn percentage_container_in_wrapping_container() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_align_items(Align::Center);
    root.set_style_width(200.0);
    root.set_style_height(200.0);
    root.set_style_justify_content(Justify::Center);

    let root_child0 = node_new(&config);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0_child0.set_style_justify_content(Justify::Center);
    root_child0_child0.set_style_width_percent(100.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child0_child1 = node_new(&config);
    root_child0_child0_child1.set_style_width(50.0);
    root_child0_child0_child1.set_style_height(50.0);
    root_child0_child0.insert_child(&root_child0_child0_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(50, root_child0.layout_left());
    assert_float_eq!(75, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(100, root_child0_child0.layout_width());
    assert_float_eq!(50, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0_child0.layout_width());
    assert_float_eq!(50, root_child0_child0_child0.layout_height());

    assert_float_eq!(50, root_child0_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child0_child1.layout_top());
    assert_float_eq!(50, root_child0_child0_child1.layout_width());
    assert_float_eq!(50, root_child0_child0_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(50, root_child0.layout_left());
    assert_float_eq!(75, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(100, root_child0_child0.layout_width());
    assert_float_eq!(50, root_child0_child0.layout_height());

    assert_float_eq!(50, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0_child0.layout_width());
    assert_float_eq!(50, root_child0_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child0_child1.layout_top());
    assert_float_eq!(50, root_child0_child0_child1.layout_width());
    assert_float_eq!(50, root_child0_child0_child1.layout_height());
}

#[test]
fn percent_absolute_position() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(60.0);
    root.set_style_height(50.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(50.0);
    root_child0.set_style_width_percent(100.0);
    root_child0.set_style_position_percent(Edge::Left, 50.0);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width_percent(100.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width_percent(100.0);
    root_child0.insert_child(&root_child0_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(60, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(30, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(60, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(60, root_child0_child0.layout_width());
    assert_float_eq!(50, root_child0_child0.layout_height());

    assert_float_eq!(60, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(60, root_child0_child1.layout_width());
    assert_float_eq!(50, root_child0_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(60, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(30, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(60, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(60, root_child0_child0.layout_width());
    assert_float_eq!(50, root_child0_child0.layout_height());

    assert_float_eq!(-60, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(60, root_child0_child1.layout_width());
    assert_float_eq!(50, root_child0_child1.layout_height());
}

#[test]
fn percent_of_minmax_main() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_min_width(60.0);
    root.set_style_max_width(60.0);
    root.set_style_height(50.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width_percent(50.0);
    root_child0.set_style_height(20.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(60, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(60, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(30, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());
}

#[test]
fn percent_of_min_main() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_min_width(60.0);
    root.set_style_height(50.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width_percent(50.0);
    root_child0.set_style_height(20.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(60, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(60, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(30, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());
}

#[test]
fn percent_of_min_main_multiple() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_min_width(60.0);
    root.set_style_height(50.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width_percent(50.0);
    root_child0.set_style_height(20.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width_percent(50.0);
    root_child1.set_style_height(20.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width_percent(50.0);
    root_child2.set_style_height(20.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(60, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(60, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(30, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(-30, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());
}

#[test]
fn percent_of_max_main() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_max_width(60.0);
    root.set_style_height(50.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width_percent(50.0);
    root_child0.set_style_height(20.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(0, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(0, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());
}

#[test]
fn percent_of_minmax_cross_stretched() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_min_width(60.0);
    root.set_style_max_width(60.0);
    root.set_style_height(50.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width_percent(50.0);
    root_child0.set_style_height(20.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(60, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(60, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(30, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());
}

#[test]
fn percent_absolute_of_minmax_cross_stretched() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_min_width(60.0);
    root.set_style_max_width(60.0);
    root.set_style_height(50.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width_percent(50.0);
    root_child0.set_style_height(20.0);
    root_child0.set_style_position_type(PositionType::Absolute);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(60, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(60, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(30, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());
}

#[test]
fn percent_of_minmax_cross_unstretched() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_min_width(60.0);
    root.set_style_max_width(60.0);
    root.set_style_height(50.0);
    root.set_style_align_items(Align::FlexStart);

    let root_child0 = node_new(&config);
    root_child0.set_style_width_percent(50.0);
    root_child0.set_style_height(20.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(60, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(60, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(30, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());
}

#[test]
fn percent_of_min_cross_unstretched() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_min_width(60.0);
    root.set_style_height(50.0);
    root.set_style_align_items(Align::FlexStart);

    let root_child0 = node_new(&config);
    root_child0.set_style_width_percent(50.0);
    root_child0.set_style_height(20.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(60, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(60, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(30, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());
}

#[test]
fn percent_of_max_cross_unstretched() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_max_width(60.0);
    root.set_style_height(50.0);
    root.set_style_align_items(Align::FlexStart);

    let root_child0 = node_new(&config);
    root_child0.set_style_width_percent(50.0);
    root_child0.set_style_height(20.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(0, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(0, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());
}
