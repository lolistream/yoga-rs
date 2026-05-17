//! Ported from `tests/generated/YGGapTest.cpp` (upstream, generated).

#[macro_use]
mod common;

use yoga::{
    Align, ConfigRef, Direction, Edge, FlexDirection, Gutter, Justify,
    NodeRef, PositionType, Wrap, YG_UNDEFINED,
};

fn config_new() -> ConfigRef { yoga::config::new_config() }
fn node_new(cfg: &ConfigRef) -> NodeRef { NodeRef::with_config(cfg.clone()) }


#[test]
fn column_gap_flexible() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(80.0);
    root.set_style_height(100.0);
    root.set_style_gap(Gutter::Column, 10.0);
    root.set_style_gap(Gutter::Row, 20.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_shrink(1.0);
    root_child0.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_flex_shrink(1.0);
    root_child1.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_flex_grow(1.0);
    root_child2.set_style_flex_shrink(1.0);
    root_child2.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(80, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(80, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn column_gap_inflexible() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(80.0);
    root.set_style_height(100.0);
    root.set_style_gap(Gutter::Column, 10.0);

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
    assert_float_eq!(80, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(80, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn column_gap_mixed_flexible() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(80.0);
    root.set_style_height(100.0);
    root.set_style_gap(Gutter::Column, 10.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_flex_shrink(1.0);
    root_child1.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(20.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(80, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(80, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn column_gap_child_margins() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(80.0);
    root.set_style_height(100.0);
    root.set_style_gap(Gutter::Column, 10.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_shrink(1.0);
    root_child0.set_style_flex_basis_percent(0.0);
    root_child0.set_style_margin(Edge::Horizontal, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_flex_shrink(1.0);
    root_child1.set_style_flex_basis_percent(0.0);
    root_child1.set_style_margin(Edge::Horizontal, 10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_flex_grow(1.0);
    root_child2.set_style_flex_shrink(1.0);
    root_child2.set_style_flex_basis_percent(0.0);
    root_child2.set_style_margin(Edge::Horizontal, 15.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(80, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(2, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(2, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(26, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(2, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(63, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(2, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(80, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(76, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(2, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(52, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(2, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(15, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(2, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn column_row_gap_wrapping() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_width(80.0);
    root.set_style_gap(Gutter::Column, 10.0);
    root.set_style_gap(Gutter::Row, 20.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root_child0.set_style_height(20.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(20.0);
    root_child1.set_style_height(20.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(20.0);
    root_child2.set_style_height(20.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(20.0);
    root_child3.set_style_height(20.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(20.0);
    root_child4.set_style_height(20.0);
    root.insert_child(&root_child4, 4);

    let root_child5 = node_new(&config);
    root_child5.set_style_width(20.0);
    root_child5.set_style_height(20.0);
    root.insert_child(&root_child5, 5);

    let root_child6 = node_new(&config);
    root_child6.set_style_width(20.0);
    root_child6.set_style_height(20.0);
    root.insert_child(&root_child6, 6);

    let root_child7 = node_new(&config);
    root_child7.set_style_width(20.0);
    root_child7.set_style_height(20.0);
    root.insert_child(&root_child7, 7);

    let root_child8 = node_new(&config);
    root_child8.set_style_width(20.0);
    root_child8.set_style_height(20.0);
    root.insert_child(&root_child8, 8);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(80, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(40, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

    assert_float_eq!(30, root_child4.layout_left());
    assert_float_eq!(40, root_child4.layout_top());
    assert_float_eq!(20, root_child4.layout_width());
    assert_float_eq!(20, root_child4.layout_height());

    assert_float_eq!(60, root_child5.layout_left());
    assert_float_eq!(40, root_child5.layout_top());
    assert_float_eq!(20, root_child5.layout_width());
    assert_float_eq!(20, root_child5.layout_height());

    assert_float_eq!(0, root_child6.layout_left());
    assert_float_eq!(80, root_child6.layout_top());
    assert_float_eq!(20, root_child6.layout_width());
    assert_float_eq!(20, root_child6.layout_height());

    assert_float_eq!(30, root_child7.layout_left());
    assert_float_eq!(80, root_child7.layout_top());
    assert_float_eq!(20, root_child7.layout_width());
    assert_float_eq!(20, root_child7.layout_height());

    assert_float_eq!(60, root_child8.layout_left());
    assert_float_eq!(80, root_child8.layout_top());
    assert_float_eq!(20, root_child8.layout_width());
    assert_float_eq!(20, root_child8.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(80, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    assert_float_eq!(60, root_child3.layout_left());
    assert_float_eq!(40, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

    assert_float_eq!(30, root_child4.layout_left());
    assert_float_eq!(40, root_child4.layout_top());
    assert_float_eq!(20, root_child4.layout_width());
    assert_float_eq!(20, root_child4.layout_height());

    assert_float_eq!(0, root_child5.layout_left());
    assert_float_eq!(40, root_child5.layout_top());
    assert_float_eq!(20, root_child5.layout_width());
    assert_float_eq!(20, root_child5.layout_height());

    assert_float_eq!(60, root_child6.layout_left());
    assert_float_eq!(80, root_child6.layout_top());
    assert_float_eq!(20, root_child6.layout_width());
    assert_float_eq!(20, root_child6.layout_height());

    assert_float_eq!(30, root_child7.layout_left());
    assert_float_eq!(80, root_child7.layout_top());
    assert_float_eq!(20, root_child7.layout_width());
    assert_float_eq!(20, root_child7.layout_height());

    assert_float_eq!(0, root_child8.layout_left());
    assert_float_eq!(80, root_child8.layout_top());
    assert_float_eq!(20, root_child8.layout_width());
    assert_float_eq!(20, root_child8.layout_height());
}

#[test]
fn column_gap_start_index() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_width(80.0);
    root.set_style_gap(Gutter::Column, 10.0);
    root.set_style_gap(Gutter::Row, 20.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root_child0.set_style_height(20.0);
    root_child0.set_style_position_type(PositionType::Absolute);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(20.0);
    root_child1.set_style_height(20.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(20.0);
    root_child2.set_style_height(20.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(20.0);
    root_child3.set_style_height(20.0);
    root.insert_child(&root_child3, 3);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(80, root.layout_width());
    assert_float_eq!(20, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(30, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    assert_float_eq!(60, root_child3.layout_left());
    assert_float_eq!(0, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(80, root.layout_width());
    assert_float_eq!(20, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(60, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(30, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(0, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());
}

#[test]
fn column_gap_justify_flex_start() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_gap(Gutter::Column, 10.0);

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

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(80, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn column_gap_justify_center() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_justify_content(Justify::Center);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_gap(Gutter::Column, 10.0);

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

    assert_float_eq!(10, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(70, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(70, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(10, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn column_gap_justify_flex_end() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_justify_content(Justify::FlexEnd);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_gap(Gutter::Column, 10.0);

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

    assert_float_eq!(20, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(80, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn column_gap_justify_space_between() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_justify_content(Justify::SpaceBetween);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_gap(Gutter::Column, 10.0);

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

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(80, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(80, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn column_gap_justify_space_around() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_justify_content(Justify::SpaceAround);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_gap(Gutter::Column, 10.0);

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

    assert_float_eq!(3, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(77, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(77, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(3, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn column_gap_justify_space_evenly() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_justify_content(Justify::SpaceEvenly);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_gap(Gutter::Column, 10.0);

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

    assert_float_eq!(5, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(75, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(75, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(5, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn column_gap_wrap_align_flex_start() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_gap(Gutter::Column, 10.0);
    root.set_style_gap(Gutter::Row, 20.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root_child0.set_style_height(20.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(20.0);
    root_child1.set_style_height(20.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(20.0);
    root_child2.set_style_height(20.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(20.0);
    root_child3.set_style_height(20.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(20.0);
    root_child4.set_style_height(20.0);
    root.insert_child(&root_child4, 4);

    let root_child5 = node_new(&config);
    root_child5.set_style_width(20.0);
    root_child5.set_style_height(20.0);
    root.insert_child(&root_child5, 5);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(40, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

    assert_float_eq!(30, root_child4.layout_left());
    assert_float_eq!(40, root_child4.layout_top());
    assert_float_eq!(20, root_child4.layout_width());
    assert_float_eq!(20, root_child4.layout_height());

    assert_float_eq!(60, root_child5.layout_left());
    assert_float_eq!(40, root_child5.layout_top());
    assert_float_eq!(20, root_child5.layout_width());
    assert_float_eq!(20, root_child5.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(80, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    assert_float_eq!(80, root_child3.layout_left());
    assert_float_eq!(40, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(40, root_child4.layout_top());
    assert_float_eq!(20, root_child4.layout_width());
    assert_float_eq!(20, root_child4.layout_height());

    assert_float_eq!(20, root_child5.layout_left());
    assert_float_eq!(40, root_child5.layout_top());
    assert_float_eq!(20, root_child5.layout_width());
    assert_float_eq!(20, root_child5.layout_height());
}

#[test]
fn column_gap_wrap_align_center() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::Center);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_gap(Gutter::Column, 10.0);
    root.set_style_gap(Gutter::Row, 20.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root_child0.set_style_height(20.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(20.0);
    root_child1.set_style_height(20.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(20.0);
    root_child2.set_style_height(20.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(20.0);
    root_child3.set_style_height(20.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(20.0);
    root_child4.set_style_height(20.0);
    root.insert_child(&root_child4, 4);

    let root_child5 = node_new(&config);
    root_child5.set_style_width(20.0);
    root_child5.set_style_height(20.0);
    root.insert_child(&root_child5, 5);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(20, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(20, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(20, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(60, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

    assert_float_eq!(30, root_child4.layout_left());
    assert_float_eq!(60, root_child4.layout_top());
    assert_float_eq!(20, root_child4.layout_width());
    assert_float_eq!(20, root_child4.layout_height());

    assert_float_eq!(60, root_child5.layout_left());
    assert_float_eq!(60, root_child5.layout_top());
    assert_float_eq!(20, root_child5.layout_width());
    assert_float_eq!(20, root_child5.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(80, root_child0.layout_left());
    assert_float_eq!(20, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(20, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(20, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    assert_float_eq!(80, root_child3.layout_left());
    assert_float_eq!(60, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(60, root_child4.layout_top());
    assert_float_eq!(20, root_child4.layout_width());
    assert_float_eq!(20, root_child4.layout_height());

    assert_float_eq!(20, root_child5.layout_left());
    assert_float_eq!(60, root_child5.layout_top());
    assert_float_eq!(20, root_child5.layout_width());
    assert_float_eq!(20, root_child5.layout_height());
}

#[test]
fn column_gap_wrap_align_flex_end() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::FlexEnd);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_gap(Gutter::Column, 10.0);
    root.set_style_gap(Gutter::Row, 20.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root_child0.set_style_height(20.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(20.0);
    root_child1.set_style_height(20.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(20.0);
    root_child2.set_style_height(20.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(20.0);
    root_child3.set_style_height(20.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(20.0);
    root_child4.set_style_height(20.0);
    root.insert_child(&root_child4, 4);

    let root_child5 = node_new(&config);
    root_child5.set_style_width(20.0);
    root_child5.set_style_height(20.0);
    root.insert_child(&root_child5, 5);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(40, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(40, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(40, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(80, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

    assert_float_eq!(30, root_child4.layout_left());
    assert_float_eq!(80, root_child4.layout_top());
    assert_float_eq!(20, root_child4.layout_width());
    assert_float_eq!(20, root_child4.layout_height());

    assert_float_eq!(60, root_child5.layout_left());
    assert_float_eq!(80, root_child5.layout_top());
    assert_float_eq!(20, root_child5.layout_width());
    assert_float_eq!(20, root_child5.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(80, root_child0.layout_left());
    assert_float_eq!(40, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(40, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(40, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    assert_float_eq!(80, root_child3.layout_left());
    assert_float_eq!(80, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(80, root_child4.layout_top());
    assert_float_eq!(20, root_child4.layout_width());
    assert_float_eq!(20, root_child4.layout_height());

    assert_float_eq!(20, root_child5.layout_left());
    assert_float_eq!(80, root_child5.layout_top());
    assert_float_eq!(20, root_child5.layout_width());
    assert_float_eq!(20, root_child5.layout_height());
}

#[test]
fn column_gap_wrap_align_space_between() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::SpaceBetween);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_gap(Gutter::Column, 10.0);
    root.set_style_gap(Gutter::Row, 20.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root_child0.set_style_height(20.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(20.0);
    root_child1.set_style_height(20.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(20.0);
    root_child2.set_style_height(20.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(20.0);
    root_child3.set_style_height(20.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(20.0);
    root_child4.set_style_height(20.0);
    root.insert_child(&root_child4, 4);

    let root_child5 = node_new(&config);
    root_child5.set_style_width(20.0);
    root_child5.set_style_height(20.0);
    root.insert_child(&root_child5, 5);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(80, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

    assert_float_eq!(30, root_child4.layout_left());
    assert_float_eq!(80, root_child4.layout_top());
    assert_float_eq!(20, root_child4.layout_width());
    assert_float_eq!(20, root_child4.layout_height());

    assert_float_eq!(60, root_child5.layout_left());
    assert_float_eq!(80, root_child5.layout_top());
    assert_float_eq!(20, root_child5.layout_width());
    assert_float_eq!(20, root_child5.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(80, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    assert_float_eq!(80, root_child3.layout_left());
    assert_float_eq!(80, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(80, root_child4.layout_top());
    assert_float_eq!(20, root_child4.layout_width());
    assert_float_eq!(20, root_child4.layout_height());

    assert_float_eq!(20, root_child5.layout_left());
    assert_float_eq!(80, root_child5.layout_top());
    assert_float_eq!(20, root_child5.layout_width());
    assert_float_eq!(20, root_child5.layout_height());
}

#[test]
fn column_gap_wrap_align_space_around() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::SpaceAround);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_gap(Gutter::Column, 10.0);
    root.set_style_gap(Gutter::Row, 20.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root_child0.set_style_height(20.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(20.0);
    root_child1.set_style_height(20.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(20.0);
    root_child2.set_style_height(20.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(20.0);
    root_child3.set_style_height(20.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(20.0);
    root_child4.set_style_height(20.0);
    root.insert_child(&root_child4, 4);

    let root_child5 = node_new(&config);
    root_child5.set_style_width(20.0);
    root_child5.set_style_height(20.0);
    root.insert_child(&root_child5, 5);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(10, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(70, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

    assert_float_eq!(30, root_child4.layout_left());
    assert_float_eq!(70, root_child4.layout_top());
    assert_float_eq!(20, root_child4.layout_width());
    assert_float_eq!(20, root_child4.layout_height());

    assert_float_eq!(60, root_child5.layout_left());
    assert_float_eq!(70, root_child5.layout_top());
    assert_float_eq!(20, root_child5.layout_width());
    assert_float_eq!(20, root_child5.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(80, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(20, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(10, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(20, root_child2.layout_height());

    assert_float_eq!(80, root_child3.layout_left());
    assert_float_eq!(70, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(70, root_child4.layout_top());
    assert_float_eq!(20, root_child4.layout_width());
    assert_float_eq!(20, root_child4.layout_height());

    assert_float_eq!(20, root_child5.layout_left());
    assert_float_eq!(70, root_child5.layout_top());
    assert_float_eq!(20, root_child5.layout_width());
    assert_float_eq!(20, root_child5.layout_height());
}

#[test]
fn column_gap_wrap_align_stretch() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_width(300.0);
    root.set_style_height(300.0);
    root.set_style_gap(Gutter::Column, 5.0);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_min_width(60.0);
    root_child0.set_style_flex_grow(1.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_min_width(60.0);
    root_child1.set_style_flex_grow(1.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_min_width(60.0);
    root_child2.set_style_flex_grow(1.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_min_width(60.0);
    root_child3.set_style_flex_grow(1.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_min_width(60.0);
    root_child4.set_style_flex_grow(1.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(71, root_child0.layout_width());
    assert_float_eq!(150, root_child0.layout_height());

    assert_float_eq!(76, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(72, root_child1.layout_width());
    assert_float_eq!(150, root_child1.layout_height());

    assert_float_eq!(153, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(71, root_child2.layout_width());
    assert_float_eq!(150, root_child2.layout_height());

    assert_float_eq!(229, root_child3.layout_left());
    assert_float_eq!(0, root_child3.layout_top());
    assert_float_eq!(71, root_child3.layout_width());
    assert_float_eq!(150, root_child3.layout_height());

    assert_float_eq!(0, root_child4.layout_left());
    assert_float_eq!(150, root_child4.layout_top());
    assert_float_eq!(300, root_child4.layout_width());
    assert_float_eq!(150, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(229, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(71, root_child0.layout_width());
    assert_float_eq!(150, root_child0.layout_height());

    assert_float_eq!(153, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(71, root_child1.layout_width());
    assert_float_eq!(150, root_child1.layout_height());

    assert_float_eq!(76, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(72, root_child2.layout_width());
    assert_float_eq!(150, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(0, root_child3.layout_top());
    assert_float_eq!(71, root_child3.layout_width());
    assert_float_eq!(150, root_child3.layout_height());

    assert_float_eq!(0, root_child4.layout_left());
    assert_float_eq!(150, root_child4.layout_top());
    assert_float_eq!(300, root_child4.layout_width());
    assert_float_eq!(150, root_child4.layout_height());
}

#[test]
fn column_gap_determines_parent_width() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_height(100.0);
    root.set_style_gap(Gutter::Column, 10.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(20.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(30.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(80, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(20, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(50, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(80, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(70, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn row_gap_align_items_stretch() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_width(100.0);
    root.set_style_height(200.0);
    root.set_style_gap(Gutter::Column, 10.0);
    root.set_style_gap(Gutter::Row, 20.0);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(20.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(20.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(20.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(20.0);
    root.insert_child(&root_child4, 4);

    let root_child5 = node_new(&config);
    root_child5.set_style_width(20.0);
    root.insert_child(&root_child5, 5);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(90, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(90, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(90, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(110, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(90, root_child3.layout_height());

    assert_float_eq!(30, root_child4.layout_left());
    assert_float_eq!(110, root_child4.layout_top());
    assert_float_eq!(20, root_child4.layout_width());
    assert_float_eq!(90, root_child4.layout_height());

    assert_float_eq!(60, root_child5.layout_left());
    assert_float_eq!(110, root_child5.layout_top());
    assert_float_eq!(20, root_child5.layout_width());
    assert_float_eq!(90, root_child5.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(80, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(90, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(90, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(90, root_child2.layout_height());

    assert_float_eq!(80, root_child3.layout_left());
    assert_float_eq!(110, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(90, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(110, root_child4.layout_top());
    assert_float_eq!(20, root_child4.layout_width());
    assert_float_eq!(90, root_child4.layout_height());

    assert_float_eq!(20, root_child5.layout_left());
    assert_float_eq!(110, root_child5.layout_top());
    assert_float_eq!(20, root_child5.layout_width());
    assert_float_eq!(90, root_child5.layout_height());
}

#[test]
fn row_gap_align_items_end() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_width(100.0);
    root.set_style_height(200.0);
    root.set_style_gap(Gutter::Column, 10.0);
    root.set_style_gap(Gutter::Row, 20.0);
    root.set_style_align_items(Align::FlexEnd);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(20.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(20.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(20.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(20.0);
    root.insert_child(&root_child4, 4);

    let root_child5 = node_new(&config);
    root_child5.set_style_width(20.0);
    root.insert_child(&root_child5, 5);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(20, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(0, root_child3.layout_height());

    assert_float_eq!(30, root_child4.layout_left());
    assert_float_eq!(20, root_child4.layout_top());
    assert_float_eq!(20, root_child4.layout_width());
    assert_float_eq!(0, root_child4.layout_height());

    assert_float_eq!(60, root_child5.layout_left());
    assert_float_eq!(20, root_child5.layout_top());
    assert_float_eq!(20, root_child5.layout_width());
    assert_float_eq!(0, root_child5.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(80, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());

    assert_float_eq!(80, root_child3.layout_left());
    assert_float_eq!(20, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(0, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(20, root_child4.layout_top());
    assert_float_eq!(20, root_child4.layout_width());
    assert_float_eq!(0, root_child4.layout_height());

    assert_float_eq!(20, root_child5.layout_left());
    assert_float_eq!(20, root_child5.layout_top());
    assert_float_eq!(20, root_child5.layout_width());
    assert_float_eq!(0, root_child5.layout_height());
}

#[test]
fn row_gap_column_child_margins() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(200.0);
    root.set_style_gap(Gutter::Row, 10.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_shrink(1.0);
    root_child0.set_style_flex_basis_percent(0.0);
    root_child0.set_style_margin(Edge::Vertical, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_flex_shrink(1.0);
    root_child1.set_style_flex_basis_percent(0.0);
    root_child1.set_style_margin(Edge::Vertical, 10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_flex_grow(1.0);
    root_child2.set_style_flex_shrink(1.0);
    root_child2.set_style_flex_basis_percent(0.0);
    root_child2.set_style_margin(Edge::Vertical, 15.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(2, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(42, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(66, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(42, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(143, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(42, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(2, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(42, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(66, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(42, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(143, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(42, root_child2.layout_height());
}

#[test]
fn row_gap_row_wrap_child_margins() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_width(100.0);
    root.set_style_height(200.0);
    root.set_style_gap(Gutter::Row, 10.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(60.0);
    root_child0.set_style_margin(Edge::Vertical, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(60.0);
    root_child1.set_style_margin(Edge::Vertical, 10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(60.0);
    root_child2.set_style_margin(Edge::Vertical, 15.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(2, root_child0.layout_top());
    assert_float_eq!(60, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(24, root_child1.layout_top());
    assert_float_eq!(60, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(59, root_child2.layout_top());
    assert_float_eq!(60, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(40, root_child0.layout_left());
    assert_float_eq!(2, root_child0.layout_top());
    assert_float_eq!(60, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(24, root_child1.layout_top());
    assert_float_eq!(60, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(40, root_child2.layout_left());
    assert_float_eq!(59, root_child2.layout_top());
    assert_float_eq!(60, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());
}

#[test]
fn row_gap_determines_parent_height() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_gap(Gutter::Row, 10.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(20.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(30.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(80, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(20, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(50, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(80, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(20, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(50, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());
}

#[test]
fn row_gap_percent_wrapping() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(300.0);
    root.set_style_height(700.0);
    root.set_style_padding(Edge::All, 10.0);
    root.set_style_gap_percent(Gutter::All, 10.0);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(100.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(100.0);
    root_child1.set_style_height(100.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(100.0);
    root_child2.set_style_height(100.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(100.0);
    root_child3.set_style_height(100.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(100.0);
    root_child4.set_style_height(100.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(700, root.layout_height());

    assert_float_eq!(10, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(138, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(10, root_child2.layout_left());
    assert_float_eq!(178, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(138, root_child3.layout_left());
    assert_float_eq!(178, root_child3.layout_top());
    assert_float_eq!(100, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(10, root_child4.layout_left());
    assert_float_eq!(346, root_child4.layout_top());
    assert_float_eq!(100, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(700, root.layout_height());

    assert_float_eq!(190, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(62, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(190, root_child2.layout_left());
    assert_float_eq!(178, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(62, root_child3.layout_left());
    assert_float_eq!(178, root_child3.layout_top());
    assert_float_eq!(100, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(190, root_child4.layout_left());
    assert_float_eq!(346, root_child4.layout_top());
    assert_float_eq!(100, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());
}

#[test]
fn row_gap_percent_determines_parent_height() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(300.0);
    root.set_style_gap_percent(Gutter::All, 10.0);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(100.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(100.0);
    root_child1.set_style_height(100.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(100.0);
    root_child2.set_style_height(100.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(100.0);
    root_child3.set_style_height(100.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(100.0);
    root_child4.set_style_height(100.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(130, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(100, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(130, root_child3.layout_left());
    assert_float_eq!(100, root_child3.layout_top());
    assert_float_eq!(100, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(0, root_child4.layout_left());
    assert_float_eq!(200, root_child4.layout_top());
    assert_float_eq!(100, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(200, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(70, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(200, root_child2.layout_left());
    assert_float_eq!(100, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(70, root_child3.layout_left());
    assert_float_eq!(100, root_child3.layout_top());
    assert_float_eq!(100, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(200, root_child4.layout_left());
    assert_float_eq!(200, root_child4.layout_top());
    assert_float_eq!(100, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());
}

#[test]
fn row_gap_percent_wrapping_with_both_content_padding_and_item_padding() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(300.0);
    root.set_style_height(700.0);
    root.set_style_padding(Edge::All, 10.0);
    root.set_style_gap_percent(Gutter::All, 10.0);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(100.0);
    root_child0.set_style_padding(Edge::All, 10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(100.0);
    root_child1.set_style_height(100.0);
    root_child1.set_style_padding(Edge::All, 10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(100.0);
    root_child2.set_style_height(100.0);
    root_child2.set_style_padding(Edge::All, 10.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(100.0);
    root_child3.set_style_height(100.0);
    root_child3.set_style_padding(Edge::All, 10.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(100.0);
    root_child4.set_style_height(100.0);
    root_child4.set_style_padding(Edge::All, 10.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(700, root.layout_height());

    assert_float_eq!(10, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(138, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(10, root_child2.layout_left());
    assert_float_eq!(178, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(138, root_child3.layout_left());
    assert_float_eq!(178, root_child3.layout_top());
    assert_float_eq!(100, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(10, root_child4.layout_left());
    assert_float_eq!(346, root_child4.layout_top());
    assert_float_eq!(100, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(700, root.layout_height());

    assert_float_eq!(190, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(62, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(190, root_child2.layout_left());
    assert_float_eq!(178, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(62, root_child3.layout_left());
    assert_float_eq!(178, root_child3.layout_top());
    assert_float_eq!(100, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(190, root_child4.layout_left());
    assert_float_eq!(346, root_child4.layout_top());
    assert_float_eq!(100, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());
}

#[test]
fn row_gap_percent_wrapping_with_both_content_padding() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(300.0);
    root.set_style_height(700.0);
    root.set_style_padding(Edge::All, 10.0);
    root.set_style_gap_percent(Gutter::All, 10.0);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(100.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(100.0);
    root_child1.set_style_height(100.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(100.0);
    root_child2.set_style_height(100.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(100.0);
    root_child3.set_style_height(100.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(100.0);
    root_child4.set_style_height(100.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(700, root.layout_height());

    assert_float_eq!(10, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(138, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(10, root_child2.layout_left());
    assert_float_eq!(178, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(138, root_child3.layout_left());
    assert_float_eq!(178, root_child3.layout_top());
    assert_float_eq!(100, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(10, root_child4.layout_left());
    assert_float_eq!(346, root_child4.layout_top());
    assert_float_eq!(100, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(700, root.layout_height());

    assert_float_eq!(190, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(62, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(190, root_child2.layout_left());
    assert_float_eq!(178, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(62, root_child3.layout_left());
    assert_float_eq!(178, root_child3.layout_top());
    assert_float_eq!(100, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(190, root_child4.layout_left());
    assert_float_eq!(346, root_child4.layout_top());
    assert_float_eq!(100, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());
}

#[test]
fn row_gap_percent_wrapping_with_content_margin() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(300.0);
    root.set_style_height(700.0);
    root.set_style_margin(Edge::All, 10.0);
    root.set_style_gap_percent(Gutter::All, 10.0);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(100.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(100.0);
    root_child1.set_style_height(100.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(100.0);
    root_child2.set_style_height(100.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(100.0);
    root_child3.set_style_height(100.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(100.0);
    root_child4.set_style_height(100.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(10, root.layout_left());
    assert_float_eq!(10, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(700, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(130, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(170, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(130, root_child3.layout_left());
    assert_float_eq!(170, root_child3.layout_top());
    assert_float_eq!(100, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(0, root_child4.layout_left());
    assert_float_eq!(340, root_child4.layout_top());
    assert_float_eq!(100, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(10, root.layout_left());
    assert_float_eq!(10, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(700, root.layout_height());

    assert_float_eq!(200, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(70, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(200, root_child2.layout_left());
    assert_float_eq!(170, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(70, root_child3.layout_left());
    assert_float_eq!(170, root_child3.layout_top());
    assert_float_eq!(100, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(200, root_child4.layout_left());
    assert_float_eq!(340, root_child4.layout_top());
    assert_float_eq!(100, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());
}

#[test]
fn row_gap_percent_wrapping_with_content_margin_and_padding() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(300.0);
    root.set_style_height(700.0);
    root.set_style_margin(Edge::All, 10.0);
    root.set_style_padding(Edge::All, 10.0);
    root.set_style_gap_percent(Gutter::All, 10.0);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(100.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(100.0);
    root_child1.set_style_height(100.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(100.0);
    root_child2.set_style_height(100.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(100.0);
    root_child3.set_style_height(100.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(100.0);
    root_child4.set_style_height(100.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(10, root.layout_left());
    assert_float_eq!(10, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(700, root.layout_height());

    assert_float_eq!(10, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(138, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(10, root_child2.layout_left());
    assert_float_eq!(178, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(138, root_child3.layout_left());
    assert_float_eq!(178, root_child3.layout_top());
    assert_float_eq!(100, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(10, root_child4.layout_left());
    assert_float_eq!(346, root_child4.layout_top());
    assert_float_eq!(100, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(10, root.layout_left());
    assert_float_eq!(10, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(700, root.layout_height());

    assert_float_eq!(190, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(62, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(190, root_child2.layout_left());
    assert_float_eq!(178, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(62, root_child3.layout_left());
    assert_float_eq!(178, root_child3.layout_top());
    assert_float_eq!(100, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(190, root_child4.layout_left());
    assert_float_eq!(346, root_child4.layout_top());
    assert_float_eq!(100, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());
}

#[test]
fn row_gap_percent_wrapping_with_flexible_content() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(300.0);
    root.set_style_height(300.0);
    root.set_style_gap_percent(Gutter::All, 10.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_shrink(1.0);
    root_child0.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_flex_shrink(1.0);
    root_child1.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_flex_grow(1.0);
    root_child2.set_style_flex_shrink(1.0);
    root_child2.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(80, root_child0.layout_width());
    assert_float_eq!(300, root_child0.layout_height());

    assert_float_eq!(110, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(80, root_child1.layout_width());
    assert_float_eq!(300, root_child1.layout_height());

    assert_float_eq!(220, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(80, root_child2.layout_width());
    assert_float_eq!(300, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(220, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(80, root_child0.layout_width());
    assert_float_eq!(300, root_child0.layout_height());

    assert_float_eq!(110, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(80, root_child1.layout_width());
    assert_float_eq!(300, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(80, root_child2.layout_width());
    assert_float_eq!(300, root_child2.layout_height());
}

#[test]
fn row_gap_percent_wrapping_with_mixed_flexible_content() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(300.0);
    root.set_style_height(300.0);
    root.set_style_gap_percent(Gutter::All, 10.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_flex_shrink(1.0);
    root_child1.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width_percent(10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(300, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(200, root_child1.layout_width());
    assert_float_eq!(300, root_child1.layout_height());

    assert_float_eq!(270, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(300, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(290, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(300, root_child0.layout_height());

    assert_float_eq!(60, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(200, root_child1.layout_width());
    assert_float_eq!(300, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(300, root_child2.layout_height());
}

#[test]
fn row_gap_percent_wrapping_with_min_width() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_min_width(300.0);
    root.set_style_gap_percent(Gutter::All, 10.0);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(100.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(100.0);
    root_child1.set_style_height(100.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(100.0);
    root_child2.set_style_height(100.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(100.0);
    root_child3.set_style_height(100.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(100.0);
    root_child4.set_style_height(100.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(130, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(100, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(130, root_child3.layout_left());
    assert_float_eq!(100, root_child3.layout_top());
    assert_float_eq!(100, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(0, root_child4.layout_left());
    assert_float_eq!(200, root_child4.layout_top());
    assert_float_eq!(100, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(200, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(70, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(200, root_child2.layout_left());
    assert_float_eq!(100, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(70, root_child3.layout_left());
    assert_float_eq!(100, root_child3.layout_top());
    assert_float_eq!(100, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(200, root_child4.layout_left());
    assert_float_eq!(200, root_child4.layout_top());
    assert_float_eq!(100, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());
}
