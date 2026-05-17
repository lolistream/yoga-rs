//! Ported from `tests/generated/YGRoundingTest.cpp` (upstream, generated).

#[macro_use]
mod common;

use yoga::{ConfigRef, Direction, Edge, FlexDirection, NodeRef, PositionType, YG_UNDEFINED};

fn config_new() -> ConfigRef { yoga::config::new_config() }
fn node_new(cfg: &ConfigRef) -> NodeRef { NodeRef::with_config(cfg.clone()) }

#[test]
fn rounding_flex_basis_flex_grow_row_width_of_100() {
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
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_flex_grow(1.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(33, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(33, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(34, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(67, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(33, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(67, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(33, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(33, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(34, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(33, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn rounding_flex_basis_flex_grow_row_prime_number_width() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(113.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(1.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_flex_grow(1.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_flex_grow(1.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_flex_grow(1.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(113, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(23, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(23, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(22, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(45, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(23, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(68, root_child3.layout_left());
    assert_float_eq!(0, root_child3.layout_top());
    assert_float_eq!(22, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(90, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(23, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(113, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(23, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(68, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(22, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(45, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(23, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(23, root_child3.layout_left());
    assert_float_eq!(0, root_child3.layout_top());
    assert_float_eq!(22, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(0, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(23, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());
}

#[test]
fn rounding_flex_basis_flex_shrink_row() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(101.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_basis(100.0);
    root_child0.set_style_flex_shrink(1.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_basis(25.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_flex_basis(25.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(101, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(51, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(51, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(25, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(76, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(25, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(101, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(50, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(51, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(25, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(25, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(25, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn rounding_flex_basis_overrides_main_size() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(113.0);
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
    assert_float_eq!(113, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(64, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(64, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(25, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(89, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(24, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(113, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(64, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(64, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(25, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(89, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(24, root_child2.layout_height());
}

#[test]
fn rounding_total_fractial() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(113.4);
    root.set_style_width(87.4);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(20.3);
    root_child0.set_style_flex_grow(0.7);
    root_child0.set_style_flex_basis(50.3);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(10.0);
    root_child1.set_style_flex_grow(1.6);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(10.7);
    root_child2.set_style_flex_grow(1.1);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(87, root.layout_width());
    assert_float_eq!(113, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(87, root_child0.layout_width());
    assert_float_eq!(59, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(59, root_child1.layout_top());
    assert_float_eq!(87, root_child1.layout_width());
    assert_float_eq!(30, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(89, root_child2.layout_top());
    assert_float_eq!(87, root_child2.layout_width());
    assert_float_eq!(24, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(87, root.layout_width());
    assert_float_eq!(113, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(87, root_child0.layout_width());
    assert_float_eq!(59, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(59, root_child1.layout_top());
    assert_float_eq!(87, root_child1.layout_width());
    assert_float_eq!(30, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(89, root_child2.layout_top());
    assert_float_eq!(87, root_child2.layout_width());
    assert_float_eq!(24, root_child2.layout_height());
}

#[test]
fn rounding_total_fractial_nested() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(113.4);
    root.set_style_width(87.4);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(20.3);
    root_child0.set_style_flex_grow(0.7);
    root_child0.set_style_flex_basis(50.3);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_position(Edge::Bottom, 13.3);
    root_child0_child0.set_style_height(9.9);
    root_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0.set_style_flex_basis(0.3);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_position(Edge::Top, 13.3);
    root_child0_child1.set_style_height(1.1);
    root_child0_child1.set_style_flex_grow(4.0);
    root_child0_child1.set_style_flex_basis(0.3);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(10.0);
    root_child1.set_style_flex_grow(1.6);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(10.7);
    root_child2.set_style_flex_grow(1.1);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(87, root.layout_width());
    assert_float_eq!(113, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(87, root_child0.layout_width());
    assert_float_eq!(59, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(-13, root_child0_child0.layout_top());
    assert_float_eq!(87, root_child0_child0.layout_width());
    assert_float_eq!(12, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(25, root_child0_child1.layout_top());
    assert_float_eq!(87, root_child0_child1.layout_width());
    assert_float_eq!(47, root_child0_child1.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(59, root_child1.layout_top());
    assert_float_eq!(87, root_child1.layout_width());
    assert_float_eq!(30, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(89, root_child2.layout_top());
    assert_float_eq!(87, root_child2.layout_width());
    assert_float_eq!(24, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(87, root.layout_width());
    assert_float_eq!(113, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(87, root_child0.layout_width());
    assert_float_eq!(59, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(-13, root_child0_child0.layout_top());
    assert_float_eq!(87, root_child0_child0.layout_width());
    assert_float_eq!(12, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(25, root_child0_child1.layout_top());
    assert_float_eq!(87, root_child0_child1.layout_width());
    assert_float_eq!(47, root_child0_child1.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(59, root_child1.layout_top());
    assert_float_eq!(87, root_child1.layout_width());
    assert_float_eq!(30, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(89, root_child2.layout_top());
    assert_float_eq!(87, root_child2.layout_width());
    assert_float_eq!(24, root_child2.layout_height());
}

#[test]
fn rounding_fractial_input_1() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(113.4);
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
    assert_float_eq!(113, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(64, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(64, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(25, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(89, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(24, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(113, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(64, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(64, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(25, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(89, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(24, root_child2.layout_height());
}

#[test]
fn rounding_fractial_input_2() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(113.6);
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
    assert_float_eq!(114, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(65, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(65, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(24, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(89, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(25, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(114, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(65, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(65, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(24, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(89, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(25, root_child2.layout_height());
}

#[test]
fn rounding_fractial_input_3() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_position(Edge::Top, 0.3);
    root.set_style_height(113.4);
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
    assert_float_eq!(114, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(65, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(64, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(24, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(89, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(25, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(114, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(65, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(64, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(24, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(89, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(25, root_child2.layout_height());
}

#[test]
fn rounding_fractial_input_4() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_position(Edge::Top, 0.7);
    root.set_style_height(113.4);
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
    assert_float_eq!(1, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(113, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(64, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(64, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(25, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(89, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(24, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(1, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(113, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(64, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(64, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(25, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(89, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(24, root_child2.layout_height());
}

#[test]
fn rounding_inner_node_controversy_horizontal() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(320.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root_child0.set_style_flex_grow(1.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(10.0);
    root_child1.set_style_flex_grow(1.0);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = node_new(&config);
    root_child1_child0.set_style_height(10.0);
    root_child1_child0.set_style_flex_grow(1.0);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(10.0);
    root_child2.set_style_flex_grow(1.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(10, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(107, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(107, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(106, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(106, root_child1_child0.layout_width());
    assert_float_eq!(10, root_child1_child0.layout_height());

    assert_float_eq!(213, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(107, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(10, root.layout_height());

    assert_float_eq!(213, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(107, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(107, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(106, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(106, root_child1_child0.layout_width());
    assert_float_eq!(10, root_child1_child0.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(107, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());
}

#[test]
fn rounding_inner_node_controversy_vertical() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(320.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root_child0.set_style_flex_grow(1.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(10.0);
    root_child1.set_style_flex_grow(1.0);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = node_new(&config);
    root_child1_child0.set_style_width(10.0);
    root_child1_child0.set_style_flex_grow(1.0);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(10.0);
    root_child2.set_style_flex_grow(1.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(10, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(107, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(107, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(106, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(10, root_child1_child0.layout_width());
    assert_float_eq!(106, root_child1_child0.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(213, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(107, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(10, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(107, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(107, root_child1.layout_top());
    assert_float_eq!(10, root_child1.layout_width());
    assert_float_eq!(106, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(10, root_child1_child0.layout_width());
    assert_float_eq!(106, root_child1_child0.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(213, root_child2.layout_top());
    assert_float_eq!(10, root_child2.layout_width());
    assert_float_eq!(107, root_child2.layout_height());
}

#[test]
fn rounding_inner_node_controversy_combined() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(640.0);
    root.set_style_height(320.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_height_percent(100.0);
    root_child0.set_style_flex_grow(1.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height_percent(100.0);
    root_child1.set_style_flex_grow(1.0);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = node_new(&config);
    root_child1_child0.set_style_width_percent(100.0);
    root_child1_child0.set_style_flex_grow(1.0);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = node_new(&config);
    root_child1_child1.set_style_width_percent(100.0);
    root_child1_child1.set_style_flex_grow(1.0);
    root_child1.insert_child(&root_child1_child1, 1);

    let root_child1_child1_child0 = node_new(&config);
    root_child1_child1_child0.set_style_flex_grow(1.0);
    root_child1_child1_child0.set_style_width_percent(100.0);
    root_child1_child1.insert_child(&root_child1_child1_child0, 0);

    let root_child1_child2 = node_new(&config);
    root_child1_child2.set_style_width_percent(100.0);
    root_child1_child2.set_style_flex_grow(1.0);
    root_child1.insert_child(&root_child1_child2, 2);

    let root_child2 = node_new(&config);
    root_child2.set_style_height_percent(100.0);
    root_child2.set_style_flex_grow(1.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(640, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(213, root_child0.layout_width());
    assert_float_eq!(320, root_child0.layout_height());

    assert_float_eq!(213, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(214, root_child1.layout_width());
    assert_float_eq!(320, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(214, root_child1_child0.layout_width());
    assert_float_eq!(107, root_child1_child0.layout_height());

    assert_float_eq!(0, root_child1_child1.layout_left());
    assert_float_eq!(107, root_child1_child1.layout_top());
    assert_float_eq!(214, root_child1_child1.layout_width());
    assert_float_eq!(106, root_child1_child1.layout_height());

    assert_float_eq!(0, root_child1_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child1_child0.layout_top());
    assert_float_eq!(214, root_child1_child1_child0.layout_width());
    assert_float_eq!(106, root_child1_child1_child0.layout_height());

    assert_float_eq!(0, root_child1_child2.layout_left());
    assert_float_eq!(213, root_child1_child2.layout_top());
    assert_float_eq!(214, root_child1_child2.layout_width());
    assert_float_eq!(107, root_child1_child2.layout_height());

    assert_float_eq!(427, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(213, root_child2.layout_width());
    assert_float_eq!(320, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(640, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(427, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(213, root_child0.layout_width());
    assert_float_eq!(320, root_child0.layout_height());

    assert_float_eq!(213, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(214, root_child1.layout_width());
    assert_float_eq!(320, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(214, root_child1_child0.layout_width());
    assert_float_eq!(107, root_child1_child0.layout_height());

    assert_float_eq!(0, root_child1_child1.layout_left());
    assert_float_eq!(107, root_child1_child1.layout_top());
    assert_float_eq!(214, root_child1_child1.layout_width());
    assert_float_eq!(106, root_child1_child1.layout_height());

    assert_float_eq!(0, root_child1_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child1_child0.layout_top());
    assert_float_eq!(214, root_child1_child1_child0.layout_width());
    assert_float_eq!(106, root_child1_child1_child0.layout_height());

    assert_float_eq!(0, root_child1_child2.layout_left());
    assert_float_eq!(213, root_child1_child2.layout_top());
    assert_float_eq!(214, root_child1_child2.layout_width());
    assert_float_eq!(107, root_child1_child2.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(213, root_child2.layout_width());
    assert_float_eq!(320, root_child2.layout_height());
}
