//! Ported from `tests/generated/YGFlexTest.cpp` (upstream, generated).

#[macro_use]
mod common;

use yoga::{
    ConfigRef, Direction, FlexDirection,
    NodeRef, PositionType, YG_UNDEFINED,
};

fn config_new() -> ConfigRef { yoga::config::new_config() }
fn node_new(cfg: &ConfigRef) -> NodeRef { NodeRef::with_config(cfg.clone()) }


#[test]
fn flex_basis_flex_grow_column() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_basis(50.0);
    root_child0.set_style_flex_grow(1.0);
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
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(75, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(75, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(25, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(75, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(75, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(25, root_child1.layout_height());
}

#[test]
fn flex_shrink_flex_grow_row() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(500.0);
    root.set_style_height(500.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(500.0);
    root_child0.set_style_height(100.0);
    root_child0.set_style_flex_shrink(1.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(500.0);
    root_child1.set_style_height(100.0);
    root_child1.set_style_flex_shrink(1.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(250, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(250, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(250, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(250, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(250, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(250, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());
}

#[test]
fn flex_shrink_flex_grow_child_flex_shrink_other_child() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(500.0);
    root.set_style_height(500.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(500.0);
    root_child0.set_style_height(100.0);
    root_child0.set_style_flex_shrink(1.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(500.0);
    root_child1.set_style_height(100.0);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_flex_shrink(1.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(250, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(250, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(250, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(250, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(250, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(250, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());
}

#[test]
fn flex_basis_flex_grow_row() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_basis(50.0);
    root_child0.set_style_flex_grow(1.0);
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
    assert_float_eq!(75, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(75, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(25, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(25, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(75, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(25, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());
}

#[test]
fn flex_basis_flex_shrink_column() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_basis(100.0);
    root_child0.set_style_flex_shrink(1.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_basis(50.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(50, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(50, root_child1.layout_height());
}

#[test]
fn flex_basis_flex_shrink_row() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_basis(100.0);
    root_child0.set_style_flex_shrink(1.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_basis(50.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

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
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());
}

#[test]
fn flex_shrink_to_zero() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(75.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(50.0);
    root_child1.set_style_flex_shrink(1.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root_child2.set_style_height(50.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(50, root.layout_width());
    assert_float_eq!(75, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(50, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(50, root.layout_width());
    assert_float_eq!(75, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(50, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());
}

#[test]
fn flex_basis_overrides_main_size() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(20.0);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_basis(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(10.0);
    root_child1.set_style_flex_grow(1.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(10.0);
    root_child2.set_style_flex_grow(1.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(60, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(60, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(80, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(60, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(60, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(80, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());
}

#[test]
fn flex_grow_shrink_at_most() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = node_new(&config);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0.set_style_flex_shrink(1.0);
    root_child0.insert_child(&root_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(100, root_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(100, root_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0.layout_height());
}

#[test]
fn flex_grow_less_than_factor_one() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(500.0);
    root.set_style_width(200.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(0.2);
    root_child0.set_style_flex_basis(40.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(0.2);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_flex_grow(0.4);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(132, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(132, root_child1.layout_top());
    assert_float_eq!(200, root_child1.layout_width());
    assert_float_eq!(92, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(224, root_child2.layout_top());
    assert_float_eq!(200, root_child2.layout_width());
    assert_float_eq!(184, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(132, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(132, root_child1.layout_top());
    assert_float_eq!(200, root_child1.layout_width());
    assert_float_eq!(92, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(224, root_child2.layout_top());
    assert_float_eq!(200, root_child2.layout_width());
    assert_float_eq!(184, root_child2.layout_height());
}
