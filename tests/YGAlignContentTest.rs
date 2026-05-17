//! Ported from `tests/generated/YGAlignContentTest.cpp` (upstream, generated).

#[macro_use]
mod common;

use yoga::{
    Align, ConfigRef, Direction, Edge, FlexDirection, Gutter, Justify, NodeRef, PositionType,
    Wrap, YG_UNDEFINED,
};

fn config_new() -> ConfigRef { yoga::config::new_config() }
fn node_new(cfg: &ConfigRef) -> NodeRef { NodeRef::with_config(cfg.clone()) }

#[test]
fn align_content_flex_start_nowrap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(140.0);
    root.set_style_height(120.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());
}

#[test]
fn align_content_flex_start_wrap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(140.0);
    root.set_style_height(120.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root_child2.set_style_height(10.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root_child3.set_style_height(10.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(50.0);
    root_child4.set_style_height(10.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(10, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    assert_float_eq!(50, root_child3.layout_left());
    assert_float_eq!(10, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(10, root_child3.layout_height());

    assert_float_eq!(0, root_child4.layout_left());
    assert_float_eq!(20, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(10, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(90, root_child2.layout_left());
    assert_float_eq!(10, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    assert_float_eq!(40, root_child3.layout_left());
    assert_float_eq!(10, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(10, root_child3.layout_height());

    assert_float_eq!(90, root_child4.layout_left());
    assert_float_eq!(20, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(10, root_child4.layout_height());
}

#[test]
fn align_content_flex_start_wrap_singleline() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(140.0);
    root.set_style_height(120.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());
}

#[test]
fn align_content_flex_start_wrapped_negative_space() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(320.0);
    root.set_style_height(320.0);
    root.set_style_border(Edge::All, 60.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root_child0.set_style_justify_content(Justify::Center);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width_percent(80.0);
    root_child0_child0.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width_percent(80.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width_percent(80.0);
    root_child0_child2.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(20, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(40, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(20, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(40, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());
}

#[test]
fn align_content_flex_start_wrapped_negative_space_gap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(320.0);
    root.set_style_height(320.0);
    root.set_style_border(Edge::All, 60.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root_child0.set_style_justify_content(Justify::Center);
    root_child0.set_style_height(10.0);
    root_child0.set_style_gap(Gutter::All, 10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width_percent(80.0);
    root_child0_child0.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width_percent(80.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width_percent(80.0);
    root_child0_child2.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(30, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(60, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(30, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(60, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());
}

#[test]
fn align_content_flex_start_without_height_on_children() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root_child3.set_style_height(10.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(50.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(10, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(10, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(10, root_child3.layout_height());

    assert_float_eq!(0, root_child4.layout_left());
    assert_float_eq!(20, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(0, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(50, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(50, root_child2.layout_left());
    assert_float_eq!(10, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());

    assert_float_eq!(50, root_child3.layout_left());
    assert_float_eq!(10, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(10, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(20, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(0, root_child4.layout_height());
}

#[test]
fn align_content_flex_start_with_flex() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(120.0);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_flex_basis_percent(0.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root_child3.set_style_flex_grow(1.0);
    root_child3.set_style_flex_shrink(1.0);
    root_child3.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(50.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(40, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(40, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(40, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(80, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(80, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(40, root_child3.layout_height());

    assert_float_eq!(0, root_child4.layout_left());
    assert_float_eq!(120, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(0, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(50, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(40, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(40, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(40, root_child1.layout_height());

    assert_float_eq!(50, root_child2.layout_left());
    assert_float_eq!(80, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());

    assert_float_eq!(50, root_child3.layout_left());
    assert_float_eq!(80, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(40, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(120, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(0, root_child4.layout_height());
}

#[test]
fn align_content_flex_end_nowrap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(140.0);
    root.set_style_height(120.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::FlexEnd);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());
}

#[test]
fn align_content_flex_end_wrap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(140.0);
    root.set_style_height(120.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::FlexEnd);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root_child2.set_style_height(10.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root_child3.set_style_height(10.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(50.0);
    root_child4.set_style_height(10.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(90, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(90, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(100, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    assert_float_eq!(50, root_child3.layout_left());
    assert_float_eq!(100, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(10, root_child3.layout_height());

    assert_float_eq!(0, root_child4.layout_left());
    assert_float_eq!(110, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(10, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(90, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(90, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(90, root_child2.layout_left());
    assert_float_eq!(100, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    assert_float_eq!(40, root_child3.layout_left());
    assert_float_eq!(100, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(10, root_child3.layout_height());

    assert_float_eq!(90, root_child4.layout_left());
    assert_float_eq!(110, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(10, root_child4.layout_height());
}

#[test]
fn align_content_flex_end_wrap_singleline() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(140.0);
    root.set_style_height(120.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::FlexEnd);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(110, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(110, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(110, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(110, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());
}

#[test]
fn align_content_flex_end_wrapped_negative_space() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(320.0);
    root.set_style_height(320.0);
    root.set_style_border(Edge::All, 60.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root_child0.set_style_align_content(Align::FlexEnd);
    root_child0.set_style_justify_content(Justify::Center);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width_percent(80.0);
    root_child0_child0.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width_percent(80.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width_percent(80.0);
    root_child0_child2.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(-50, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(-30, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(-10, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(-50, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(-30, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(-10, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());
}

#[test]
fn align_content_flex_end_wrapped_negative_space_gap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(320.0);
    root.set_style_height(320.0);
    root.set_style_border(Edge::All, 60.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root_child0.set_style_align_content(Align::FlexEnd);
    root_child0.set_style_justify_content(Justify::Center);
    root_child0.set_style_height(10.0);
    root_child0.set_style_gap(Gutter::All, 10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width_percent(80.0);
    root_child0_child0.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width_percent(80.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width_percent(80.0);
    root_child0_child2.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(-70, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(-40, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(-10, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(-70, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(-40, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(-10, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());
}

#[test]
fn align_content_center_nowrap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(140.0);
    root.set_style_height(120.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());
}

#[test]
fn align_content_center_wrap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(140.0);
    root.set_style_height(120.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root_child2.set_style_height(10.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root_child3.set_style_height(10.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(50.0);
    root_child4.set_style_height(10.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(45, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(45, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(55, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    assert_float_eq!(50, root_child3.layout_left());
    assert_float_eq!(55, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(10, root_child3.layout_height());

    assert_float_eq!(0, root_child4.layout_left());
    assert_float_eq!(65, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(10, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(45, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(45, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(90, root_child2.layout_left());
    assert_float_eq!(55, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    assert_float_eq!(40, root_child3.layout_left());
    assert_float_eq!(55, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(10, root_child3.layout_height());

    assert_float_eq!(90, root_child4.layout_left());
    assert_float_eq!(65, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(10, root_child4.layout_height());
}

#[test]
fn align_content_center_wrap_singleline() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(140.0);
    root.set_style_height(120.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(55, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(55, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(55, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(55, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());
}

#[test]
fn align_content_center_wrapped_negative_space() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(320.0);
    root.set_style_height(320.0);
    root.set_style_border(Edge::All, 60.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root_child0.set_style_align_content(Align::Center);
    root_child0.set_style_justify_content(Justify::Center);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width_percent(80.0);
    root_child0_child0.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width_percent(80.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width_percent(80.0);
    root_child0_child2.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(-25, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(-5, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(15, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(-25, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(-5, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(15, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());
}

#[test]
fn align_content_center_wrapped_negative_space_gap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(320.0);
    root.set_style_height(320.0);
    root.set_style_border(Edge::All, 60.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root_child0.set_style_align_content(Align::Center);
    root_child0.set_style_justify_content(Justify::Center);
    root_child0.set_style_height(10.0);
    root_child0.set_style_gap(Gutter::All, 10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width_percent(80.0);
    root_child0_child0.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width_percent(80.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width_percent(80.0);
    root_child0_child2.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(-35, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(-5, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(25, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(-35, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(-5, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(25, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());
}

#[test]
fn align_content_space_between_nowrap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(140.0);
    root.set_style_height(120.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::SpaceBetween);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());
}

#[test]
fn align_content_space_between_wrap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(140.0);
    root.set_style_height(120.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::SpaceBetween);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root_child2.set_style_height(10.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root_child3.set_style_height(10.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(50.0);
    root_child4.set_style_height(10.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(55, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    assert_float_eq!(50, root_child3.layout_left());
    assert_float_eq!(55, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(10, root_child3.layout_height());

    assert_float_eq!(0, root_child4.layout_left());
    assert_float_eq!(110, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(10, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(90, root_child2.layout_left());
    assert_float_eq!(55, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    assert_float_eq!(40, root_child3.layout_left());
    assert_float_eq!(55, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(10, root_child3.layout_height());

    assert_float_eq!(90, root_child4.layout_left());
    assert_float_eq!(110, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(10, root_child4.layout_height());
}

#[test]
fn align_content_space_between_wrap_singleline() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(140.0);
    root.set_style_height(120.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::SpaceBetween);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());
}

#[test]
fn align_content_space_between_wrapped_negative_space() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(320.0);
    root.set_style_height(320.0);
    root.set_style_border(Edge::All, 60.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root_child0.set_style_align_content(Align::SpaceBetween);
    root_child0.set_style_justify_content(Justify::Center);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width_percent(80.0);
    root_child0_child0.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width_percent(80.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width_percent(80.0);
    root_child0_child2.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(20, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(40, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(20, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(40, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());
}

#[test]
fn align_content_space_between_wrapped_negative_space_row_reverse() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(320.0);
    root.set_style_height(320.0);
    root.set_style_border(Edge::All, 60.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root_child0.set_style_align_content(Align::SpaceBetween);
    root_child0.set_style_justify_content(Justify::Center);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width_percent(80.0);
    root_child0_child0.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width_percent(80.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width_percent(80.0);
    root_child0_child2.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(20, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(40, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(20, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(40, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());
}

#[test]
fn align_content_space_between_wrapped_negative_space_gap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(320.0);
    root.set_style_height(320.0);
    root.set_style_border(Edge::All, 60.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root_child0.set_style_align_content(Align::SpaceBetween);
    root_child0.set_style_justify_content(Justify::Center);
    root_child0.set_style_height(10.0);
    root_child0.set_style_gap(Gutter::All, 10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width_percent(80.0);
    root_child0_child0.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width_percent(80.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width_percent(80.0);
    root_child0_child2.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(30, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(60, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(30, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(60, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());
}

#[test]
fn align_content_space_around_nowrap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(140.0);
    root.set_style_height(120.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::SpaceAround);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());
}

#[test]
fn align_content_space_around_wrap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(140.0);
    root.set_style_height(120.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::SpaceAround);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root_child2.set_style_height(10.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root_child3.set_style_height(10.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(50.0);
    root_child4.set_style_height(10.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(15, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(15, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(55, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    assert_float_eq!(50, root_child3.layout_left());
    assert_float_eq!(55, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(10, root_child3.layout_height());

    assert_float_eq!(0, root_child4.layout_left());
    assert_float_eq!(95, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(10, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(15, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(15, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(90, root_child2.layout_left());
    assert_float_eq!(55, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    assert_float_eq!(40, root_child3.layout_left());
    assert_float_eq!(55, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(10, root_child3.layout_height());

    assert_float_eq!(90, root_child4.layout_left());
    assert_float_eq!(95, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(10, root_child4.layout_height());
}

#[test]
fn align_content_space_around_wrap_singleline() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(140.0);
    root.set_style_height(120.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::SpaceAround);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(55, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(55, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(55, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(55, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());
}

#[test]
fn align_content_space_around_wrapped_negative_space() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(320.0);
    root.set_style_height(320.0);
    root.set_style_border(Edge::All, 60.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root_child0.set_style_align_content(Align::SpaceAround);
    root_child0.set_style_justify_content(Justify::Center);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width_percent(80.0);
    root_child0_child0.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width_percent(80.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width_percent(80.0);
    root_child0_child2.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(20, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(40, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(20, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(40, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());
}

#[test]
fn align_content_space_around_wrapped_negative_space_row_reverse() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(320.0);
    root.set_style_height(320.0);
    root.set_style_border(Edge::All, 60.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::RowReverse);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root_child0.set_style_align_content(Align::SpaceAround);
    root_child0.set_style_justify_content(Justify::Center);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width_percent(80.0);
    root_child0_child0.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width_percent(80.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width_percent(80.0);
    root_child0_child2.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(20, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(40, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(20, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(40, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());
}

#[test]
fn align_content_space_around_wrapped_negative_space_gap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(320.0);
    root.set_style_height(320.0);
    root.set_style_border(Edge::All, 60.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root_child0.set_style_align_content(Align::SpaceAround);
    root_child0.set_style_justify_content(Justify::Center);
    root_child0.set_style_height(10.0);
    root_child0.set_style_gap(Gutter::All, 10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width_percent(80.0);
    root_child0_child0.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width_percent(80.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width_percent(80.0);
    root_child0_child2.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(30, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(60, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(30, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(60, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());
}

#[test]
fn align_content_space_evenly_nowrap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(140.0);
    root.set_style_height(120.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::SpaceEvenly);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());
}

#[test]
fn align_content_space_evenly_wrap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(140.0);
    root.set_style_height(120.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::SpaceEvenly);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root_child2.set_style_height(10.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root_child3.set_style_height(10.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(50.0);
    root_child4.set_style_height(10.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(23, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(23, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(55, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    assert_float_eq!(50, root_child3.layout_left());
    assert_float_eq!(55, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(10, root_child3.layout_height());

    assert_float_eq!(0, root_child4.layout_left());
    assert_float_eq!(88, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(10, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(23, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(23, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    assert_float_eq!(90, root_child2.layout_left());
    assert_float_eq!(55, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(10, root_child2.layout_height());

    assert_float_eq!(40, root_child3.layout_left());
    assert_float_eq!(55, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(10, root_child3.layout_height());

    assert_float_eq!(90, root_child4.layout_left());
    assert_float_eq!(88, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(10, root_child4.layout_height());
}

#[test]
fn align_content_space_evenly_wrap_singleline() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(140.0);
    root.set_style_height(120.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::SpaceEvenly);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(55, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(55, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(140, root.layout_width());
    assert_float_eq!(120, root.layout_height());

    assert_float_eq!(90, root_child0.layout_left());
    assert_float_eq!(55, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(55, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(10, root_child1.layout_height());
}

#[test]
fn align_content_space_evenly_wrapped_negative_space() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(320.0);
    root.set_style_height(320.0);
    root.set_style_border(Edge::All, 60.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root_child0.set_style_align_content(Align::SpaceEvenly);
    root_child0.set_style_justify_content(Justify::Center);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width_percent(80.0);
    root_child0_child0.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width_percent(80.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width_percent(80.0);
    root_child0_child2.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(20, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(40, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(20, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(40, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());
}

#[test]
fn align_content_space_evenly_wrapped_negative_space_gap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(320.0);
    root.set_style_height(320.0);
    root.set_style_border(Edge::All, 60.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root_child0.set_style_align_content(Align::SpaceEvenly);
    root_child0.set_style_justify_content(Justify::Center);
    root_child0.set_style_height(10.0);
    root_child0.set_style_gap(Gutter::All, 10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width_percent(80.0);
    root_child0_child0.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width_percent(80.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child2 = node_new(&config);
    root_child0_child2.set_style_width_percent(80.0);
    root_child0_child2.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(30, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(60, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(320, root.layout_width());
    assert_float_eq!(320, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(60, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(20, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(160, root_child0_child0.layout_width());
    assert_float_eq!(20, root_child0_child0.layout_height());

    assert_float_eq!(20, root_child0_child1.layout_left());
    assert_float_eq!(30, root_child0_child1.layout_top());
    assert_float_eq!(160, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    assert_float_eq!(20, root_child0_child2.layout_left());
    assert_float_eq!(60, root_child0_child2.layout_top());
    assert_float_eq!(160, root_child0_child2.layout_width());
    assert_float_eq!(20, root_child0_child2.layout_height());
}

#[test]
fn align_content_stretch() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(150.0);
    root.set_style_height(100.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(50.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(0, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(0, root_child3.layout_height());

    assert_float_eq!(0, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(0, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(100, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(100, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(0, root_child2.layout_height());

    assert_float_eq!(100, root_child3.layout_left());
    assert_float_eq!(0, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(0, root_child3.layout_height());

    assert_float_eq!(100, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(0, root_child4.layout_height());
}

#[test]
fn align_content_stretch_row() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(150.0);
    root.set_style_height(100.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(50.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(50, root_child1.layout_height());

    assert_float_eq!(100, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(50, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(50, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(50, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(50, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    assert_float_eq!(100, root_child3.layout_left());
    assert_float_eq!(50, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(50, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(50, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());
}

#[test]
fn align_content_stretch_row_with_children() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(150.0);
    root.set_style_height(100.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0.set_style_flex_shrink(1.0);
    root_child0_child0.set_style_flex_basis_percent(0.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(50.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(50, root_child0_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(50, root_child1.layout_height());

    assert_float_eq!(100, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(50, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(50, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(50, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(50, root_child0_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(50, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    assert_float_eq!(100, root_child3.layout_left());
    assert_float_eq!(50, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(50, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(50, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());
}

#[test]
fn align_content_stretch_row_with_flex() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(150.0);
    root.set_style_height(100.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_flex_shrink(1.0);
    root_child1.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root_child3.set_style_flex_grow(1.0);
    root_child3.set_style_flex_shrink(1.0);
    root_child3.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(50.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(0, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(50, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(100, root_child3.layout_left());
    assert_float_eq!(0, root_child3.layout_top());
    assert_float_eq!(0, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(100, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(100, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(0, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(50, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(50, root_child3.layout_left());
    assert_float_eq!(0, root_child3.layout_top());
    assert_float_eq!(0, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(0, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());
}

#[test]
fn align_content_stretch_row_with_flex_no_shrink() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(150.0);
    root.set_style_height(100.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_flex_shrink(1.0);
    root_child1.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root_child3.set_style_flex_grow(1.0);
    root_child3.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(50.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(0, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(50, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(100, root_child3.layout_left());
    assert_float_eq!(0, root_child3.layout_top());
    assert_float_eq!(0, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(100, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(100, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(0, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(50, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    assert_float_eq!(50, root_child3.layout_left());
    assert_float_eq!(0, root_child3.layout_top());
    assert_float_eq!(0, root_child3.layout_width());
    assert_float_eq!(100, root_child3.layout_height());

    assert_float_eq!(0, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(100, root_child4.layout_height());
}

#[test]
fn align_content_stretch_row_with_margin() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(150.0);
    root.set_style_height(100.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_margin(Edge::All, 10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root_child3.set_style_margin(Edge::All, 10.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(50.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(40, root_child0.layout_height());

    assert_float_eq!(60, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(40, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(40, root_child2.layout_height());

    assert_float_eq!(60, root_child3.layout_left());
    assert_float_eq!(50, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

    assert_float_eq!(0, root_child4.layout_left());
    assert_float_eq!(80, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(20, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(40, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(100, root_child2.layout_left());
    assert_float_eq!(40, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(40, root_child2.layout_height());

    assert_float_eq!(40, root_child3.layout_left());
    assert_float_eq!(50, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

    assert_float_eq!(100, root_child4.layout_left());
    assert_float_eq!(80, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(20, root_child4.layout_height());
}

#[test]
fn align_content_stretch_row_with_padding() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(150.0);
    root.set_style_height(100.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_padding(Edge::All, 10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root_child3.set_style_padding(Edge::All, 10.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(50.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(50, root_child1.layout_height());

    assert_float_eq!(100, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(50, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(50, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(50, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(50, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    assert_float_eq!(100, root_child3.layout_left());
    assert_float_eq!(50, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(50, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(50, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());
}

#[test]
fn align_content_stretch_row_with_single_row() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(150.0);
    root.set_style_height(100.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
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
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());
}

#[test]
fn align_content_stretch_row_with_fixed_height() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(150.0);
    root.set_style_height(100.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(60.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(50.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(80, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(60, root_child1.layout_height());

    assert_float_eq!(100, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(80, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(80, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(80, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(20, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(80, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(60, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(80, root_child2.layout_height());

    assert_float_eq!(100, root_child3.layout_left());
    assert_float_eq!(80, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(20, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(80, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(20, root_child4.layout_height());
}

#[test]
fn align_content_stretch_row_with_max_height() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(150.0);
    root.set_style_height(100.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_max_height(20.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(50.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(100, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(50, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(50, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(50, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    assert_float_eq!(100, root_child3.layout_left());
    assert_float_eq!(50, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(50, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(50, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());
}

#[test]
fn align_content_stretch_row_with_min_height() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(150.0);
    root.set_style_height(100.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_min_height(80.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(50.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_width(50.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(90, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(90, root_child1.layout_height());

    assert_float_eq!(100, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(90, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(90, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(10, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(90, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(10, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(90, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(90, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(90, root_child2.layout_height());

    assert_float_eq!(100, root_child3.layout_left());
    assert_float_eq!(90, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(10, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(90, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(10, root_child4.layout_height());
}

#[test]
fn align_content_stretch_column() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(150.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0.set_style_flex_shrink(1.0);
    root_child0_child0.set_style_flex_basis_percent(0.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(50.0);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_flex_shrink(1.0);
    root_child1.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(50.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_height(50.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_height(50.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(150, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(50, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(50, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(100, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(50, root_child3.layout_height());

    assert_float_eq!(50, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(150, root.layout_height());

    assert_float_eq!(50, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(50, root_child0_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    assert_float_eq!(50, root_child2.layout_left());
    assert_float_eq!(50, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    assert_float_eq!(50, root_child3.layout_left());
    assert_float_eq!(100, root_child3.layout_top());
    assert_float_eq!(50, root_child3.layout_width());
    assert_float_eq!(50, root_child3.layout_height());

    assert_float_eq!(0, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(50, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());
}

#[test]
fn align_content_stretch_is_not_overriding_align_items() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(100.0);
    root_child0.set_style_align_items(Align::Center);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_align_content(Align::Stretch);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_height(10.0);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_align_content(Align::Stretch);
    root_child0.insert_child(&root_child0_child0, 0);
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
    assert_float_eq!(45, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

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
    assert_float_eq!(45, root_child0_child0.layout_top());
    assert_float_eq!(10, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());
}

#[test]
fn align_content_stretch_with_min_cross_axis() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(500.0);
    root.set_style_min_height(500.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(400.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(400.0);
    root_child1.set_style_height(200.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(400, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(250, root_child1.layout_top());
    assert_float_eq!(400, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(400, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(100, root_child1.layout_left());
    assert_float_eq!(250, root_child1.layout_top());
    assert_float_eq!(400, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());
}

#[test]
fn align_content_stretch_with_max_cross_axis() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(500.0);
    root.set_style_max_height(500.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(400.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(400.0);
    root_child1.set_style_height(200.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(400, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(400, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(200, root_child1.layout_top());
    assert_float_eq!(400, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(400, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(400, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(100, root_child1.layout_left());
    assert_float_eq!(200, root_child1.layout_top());
    assert_float_eq!(400, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());
}

#[test]
fn align_content_stretch_with_max_cross_axis_and_border_padding() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(500.0);
    root.set_style_max_height(500.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::Stretch);
    root.set_style_border(Edge::All, 5.0);
    root.set_style_padding(Edge::All, 2.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(400.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(400.0);
    root_child1.set_style_height(200.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(414, root.layout_height());

    assert_float_eq!(7, root_child0.layout_left());
    assert_float_eq!(7, root_child0.layout_top());
    assert_float_eq!(400, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(7, root_child1.layout_left());
    assert_float_eq!(207, root_child1.layout_top());
    assert_float_eq!(400, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(414, root.layout_height());

    assert_float_eq!(93, root_child0.layout_left());
    assert_float_eq!(7, root_child0.layout_top());
    assert_float_eq!(400, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(93, root_child1.layout_left());
    assert_float_eq!(207, root_child1.layout_top());
    assert_float_eq!(400, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());
}

#[test]
fn align_content_space_evenly_with_min_cross_axis() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(500.0);
    root.set_style_min_height(500.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::SpaceEvenly);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(400.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(400.0);
    root_child1.set_style_height(200.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(33, root_child0.layout_top());
    assert_float_eq!(400, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(267, root_child1.layout_top());
    assert_float_eq!(400, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(33, root_child0.layout_top());
    assert_float_eq!(400, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(100, root_child1.layout_left());
    assert_float_eq!(267, root_child1.layout_top());
    assert_float_eq!(400, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());
}

#[test]
fn align_content_space_evenly_with_max_cross_axis() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(500.0);
    root.set_style_max_height(500.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::SpaceEvenly);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(400.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(400.0);
    root_child1.set_style_height(200.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(400, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(400, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(200, root_child1.layout_top());
    assert_float_eq!(400, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(400, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(400, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(100, root_child1.layout_left());
    assert_float_eq!(200, root_child1.layout_top());
    assert_float_eq!(400, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());
}

#[test]
fn align_content_space_evenly_with_max_cross_axis_violated() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(500.0);
    root.set_style_max_height(300.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::SpaceEvenly);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(400.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(400.0);
    root_child1.set_style_height(200.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(400, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(200, root_child1.layout_top());
    assert_float_eq!(400, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(400, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(100, root_child1.layout_left());
    assert_float_eq!(200, root_child1.layout_top());
    assert_float_eq!(400, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());
}

#[test]
fn align_content_space_evenly_with_max_cross_axis_violated_padding_and_border() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(500.0);
    root.set_style_max_height(300.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::SpaceEvenly);
    root.set_style_border(Edge::All, 5.0);
    root.set_style_padding(Edge::All, 2.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(400.0);
    root_child0.set_style_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(400.0);
    root_child1.set_style_height(200.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(7, root_child0.layout_left());
    assert_float_eq!(7, root_child0.layout_top());
    assert_float_eq!(400, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(7, root_child1.layout_left());
    assert_float_eq!(207, root_child1.layout_top());
    assert_float_eq!(400, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(93, root_child0.layout_left());
    assert_float_eq!(7, root_child0.layout_top());
    assert_float_eq!(400, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(93, root_child1.layout_left());
    assert_float_eq!(207, root_child1.layout_top());
    assert_float_eq!(400, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());
}

#[test]
fn align_content_space_around_and_align_items_flex_end_with_flex_wrap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(300.0);
    root.set_style_height(300.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::SpaceAround);
    root.set_style_align_items(Align::FlexEnd);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(50.0);
    root_child0.set_style_width(150.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(100.0);
    root_child1.set_style_width(120.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(50.0);
    root_child2.set_style_width(120.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(88, root_child0.layout_top());
    assert_float_eq!(150, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(150, root_child1.layout_left());
    assert_float_eq!(38, root_child1.layout_top());
    assert_float_eq!(120, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(213, root_child2.layout_top());
    assert_float_eq!(120, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(150, root_child0.layout_left());
    assert_float_eq!(88, root_child0.layout_top());
    assert_float_eq!(150, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(38, root_child1.layout_top());
    assert_float_eq!(120, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(180, root_child2.layout_left());
    assert_float_eq!(213, root_child2.layout_top());
    assert_float_eq!(120, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());
}

#[test]
fn align_content_space_around_and_align_items_center_with_flex_wrap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(300.0);
    root.set_style_height(300.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::SpaceAround);
    root.set_style_align_items(Align::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(50.0);
    root_child0.set_style_width(150.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(100.0);
    root_child1.set_style_width(120.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(50.0);
    root_child2.set_style_width(120.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(63, root_child0.layout_top());
    assert_float_eq!(150, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(150, root_child1.layout_left());
    assert_float_eq!(38, root_child1.layout_top());
    assert_float_eq!(120, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(213, root_child2.layout_top());
    assert_float_eq!(120, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(150, root_child0.layout_left());
    assert_float_eq!(63, root_child0.layout_top());
    assert_float_eq!(150, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(38, root_child1.layout_top());
    assert_float_eq!(120, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(180, root_child2.layout_left());
    assert_float_eq!(213, root_child2.layout_top());
    assert_float_eq!(120, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());
}

#[test]
fn align_content_space_around_and_align_items_flex_start_with_flex_wrap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(300.0);
    root.set_style_height(300.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::SpaceAround);
    root.set_style_align_items(Align::FlexStart);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(50.0);
    root_child0.set_style_width(150.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(100.0);
    root_child1.set_style_width(120.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(50.0);
    root_child2.set_style_width(120.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(38, root_child0.layout_top());
    assert_float_eq!(150, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(150, root_child1.layout_left());
    assert_float_eq!(38, root_child1.layout_top());
    assert_float_eq!(120, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(213, root_child2.layout_top());
    assert_float_eq!(120, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(150, root_child0.layout_left());
    assert_float_eq!(38, root_child0.layout_top());
    assert_float_eq!(150, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(38, root_child1.layout_top());
    assert_float_eq!(120, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(180, root_child2.layout_left());
    assert_float_eq!(213, root_child2.layout_top());
    assert_float_eq!(120, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());
}

#[test]
fn align_content_flex_start_stretch_doesnt_influence_line_box_dim() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(400.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_padding(Edge::Top, 20.0);
    root.set_style_padding(Edge::Bottom, 20.0);
    root.set_style_padding(Edge::Left, 20.0);
    root.set_style_padding(Edge::Right, 20.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_margin(Edge::Right, 20.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_direction(FlexDirection::Row);
    root_child1.set_style_flex_wrap(Wrap::Wrap);
    root_child1.set_style_flex_shrink(1.0);
    root_child1.set_style_flex_grow(1.0);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = node_new(&config);
    root_child1_child0.set_style_height(30.0);
    root_child1_child0.set_style_width(30.0);
    root_child1_child0.set_style_margin(Edge::Right, 20.0);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = node_new(&config);
    root_child1_child1.set_style_height(30.0);
    root_child1_child1.set_style_width(30.0);
    root_child1_child1.set_style_margin(Edge::Right, 20.0);
    root_child1.insert_child(&root_child1_child1, 1);

    let root_child1_child2 = node_new(&config);
    root_child1_child2.set_style_height(30.0);
    root_child1_child2.set_style_width(30.0);
    root_child1_child2.set_style_margin(Edge::Right, 20.0);
    root_child1.insert_child(&root_child1_child2, 2);

    let root_child1_child3 = node_new(&config);
    root_child1_child3.set_style_height(30.0);
    root_child1_child3.set_style_width(30.0);
    root_child1_child3.set_style_margin(Edge::Right, 20.0);
    root_child1.insert_child(&root_child1_child3, 3);

    let root_child1_child4 = node_new(&config);
    root_child1_child4.set_style_height(30.0);
    root_child1_child4.set_style_width(30.0);
    root_child1_child4.set_style_margin(Edge::Right, 20.0);
    root_child1.insert_child(&root_child1_child4, 4);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(50.0);
    root_child2.set_style_width(50.0);
    root_child2.set_style_margin(Edge::Left, 20.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(400, root.layout_width());
    assert_float_eq!(140, root.layout_height());

    assert_float_eq!(20, root_child0.layout_left());
    assert_float_eq!(20, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(140, root_child1.layout_left());
    assert_float_eq!(20, root_child1.layout_top());
    assert_float_eq!(170, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(30, root_child1_child0.layout_width());
    assert_float_eq!(30, root_child1_child0.layout_height());

    assert_float_eq!(50, root_child1_child1.layout_left());
    assert_float_eq!(0, root_child1_child1.layout_top());
    assert_float_eq!(30, root_child1_child1.layout_width());
    assert_float_eq!(30, root_child1_child1.layout_height());

    assert_float_eq!(100, root_child1_child2.layout_left());
    assert_float_eq!(0, root_child1_child2.layout_top());
    assert_float_eq!(30, root_child1_child2.layout_width());
    assert_float_eq!(30, root_child1_child2.layout_height());

    assert_float_eq!(0, root_child1_child3.layout_left());
    assert_float_eq!(30, root_child1_child3.layout_top());
    assert_float_eq!(30, root_child1_child3.layout_width());
    assert_float_eq!(30, root_child1_child3.layout_height());

    assert_float_eq!(50, root_child1_child4.layout_left());
    assert_float_eq!(30, root_child1_child4.layout_top());
    assert_float_eq!(30, root_child1_child4.layout_width());
    assert_float_eq!(30, root_child1_child4.layout_height());

    assert_float_eq!(330, root_child2.layout_left());
    assert_float_eq!(20, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(400, root.layout_width());
    assert_float_eq!(140, root.layout_height());

    assert_float_eq!(260, root_child0.layout_left());
    assert_float_eq!(20, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child1.layout_left());
    assert_float_eq!(20, root_child1.layout_top());
    assert_float_eq!(170, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(120, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(30, root_child1_child0.layout_width());
    assert_float_eq!(30, root_child1_child0.layout_height());

    assert_float_eq!(70, root_child1_child1.layout_left());
    assert_float_eq!(0, root_child1_child1.layout_top());
    assert_float_eq!(30, root_child1_child1.layout_width());
    assert_float_eq!(30, root_child1_child1.layout_height());

    assert_float_eq!(20, root_child1_child2.layout_left());
    assert_float_eq!(0, root_child1_child2.layout_top());
    assert_float_eq!(30, root_child1_child2.layout_width());
    assert_float_eq!(30, root_child1_child2.layout_height());

    assert_float_eq!(120, root_child1_child3.layout_left());
    assert_float_eq!(30, root_child1_child3.layout_top());
    assert_float_eq!(30, root_child1_child3.layout_width());
    assert_float_eq!(30, root_child1_child3.layout_height());

    assert_float_eq!(70, root_child1_child4.layout_left());
    assert_float_eq!(30, root_child1_child4.layout_top());
    assert_float_eq!(30, root_child1_child4.layout_width());
    assert_float_eq!(30, root_child1_child4.layout_height());

    assert_float_eq!(40, root_child2.layout_left());
    assert_float_eq!(20, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());
}

#[test]
fn align_content_stretch_stretch_does_influence_line_box_dim() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(400.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_padding(Edge::Top, 20.0);
    root.set_style_padding(Edge::Bottom, 20.0);
    root.set_style_padding(Edge::Left, 20.0);
    root.set_style_padding(Edge::Right, 20.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_margin(Edge::Right, 20.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_direction(FlexDirection::Row);
    root_child1.set_style_flex_wrap(Wrap::Wrap);
    root_child1.set_style_flex_shrink(1.0);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_align_content(Align::Stretch);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = node_new(&config);
    root_child1_child0.set_style_height(30.0);
    root_child1_child0.set_style_width(30.0);
    root_child1_child0.set_style_margin(Edge::Right, 20.0);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = node_new(&config);
    root_child1_child1.set_style_height(30.0);
    root_child1_child1.set_style_width(30.0);
    root_child1_child1.set_style_margin(Edge::Right, 20.0);
    root_child1.insert_child(&root_child1_child1, 1);

    let root_child1_child2 = node_new(&config);
    root_child1_child2.set_style_height(30.0);
    root_child1_child2.set_style_width(30.0);
    root_child1_child2.set_style_margin(Edge::Right, 20.0);
    root_child1.insert_child(&root_child1_child2, 2);

    let root_child1_child3 = node_new(&config);
    root_child1_child3.set_style_height(30.0);
    root_child1_child3.set_style_width(30.0);
    root_child1_child3.set_style_margin(Edge::Right, 20.0);
    root_child1.insert_child(&root_child1_child3, 3);

    let root_child1_child4 = node_new(&config);
    root_child1_child4.set_style_height(30.0);
    root_child1_child4.set_style_width(30.0);
    root_child1_child4.set_style_margin(Edge::Right, 20.0);
    root_child1.insert_child(&root_child1_child4, 4);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(50.0);
    root_child2.set_style_width(50.0);
    root_child2.set_style_margin(Edge::Left, 20.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(400, root.layout_width());
    assert_float_eq!(140, root.layout_height());

    assert_float_eq!(20, root_child0.layout_left());
    assert_float_eq!(20, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(140, root_child1.layout_left());
    assert_float_eq!(20, root_child1.layout_top());
    assert_float_eq!(170, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(30, root_child1_child0.layout_width());
    assert_float_eq!(30, root_child1_child0.layout_height());

    assert_float_eq!(50, root_child1_child1.layout_left());
    assert_float_eq!(0, root_child1_child1.layout_top());
    assert_float_eq!(30, root_child1_child1.layout_width());
    assert_float_eq!(30, root_child1_child1.layout_height());

    assert_float_eq!(100, root_child1_child2.layout_left());
    assert_float_eq!(0, root_child1_child2.layout_top());
    assert_float_eq!(30, root_child1_child2.layout_width());
    assert_float_eq!(30, root_child1_child2.layout_height());

    assert_float_eq!(0, root_child1_child3.layout_left());
    assert_float_eq!(50, root_child1_child3.layout_top());
    assert_float_eq!(30, root_child1_child3.layout_width());
    assert_float_eq!(30, root_child1_child3.layout_height());

    assert_float_eq!(50, root_child1_child4.layout_left());
    assert_float_eq!(50, root_child1_child4.layout_top());
    assert_float_eq!(30, root_child1_child4.layout_width());
    assert_float_eq!(30, root_child1_child4.layout_height());

    assert_float_eq!(330, root_child2.layout_left());
    assert_float_eq!(20, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(400, root.layout_width());
    assert_float_eq!(140, root.layout_height());

    assert_float_eq!(260, root_child0.layout_left());
    assert_float_eq!(20, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child1.layout_left());
    assert_float_eq!(20, root_child1.layout_top());
    assert_float_eq!(170, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(120, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(30, root_child1_child0.layout_width());
    assert_float_eq!(30, root_child1_child0.layout_height());

    assert_float_eq!(70, root_child1_child1.layout_left());
    assert_float_eq!(0, root_child1_child1.layout_top());
    assert_float_eq!(30, root_child1_child1.layout_width());
    assert_float_eq!(30, root_child1_child1.layout_height());

    assert_float_eq!(20, root_child1_child2.layout_left());
    assert_float_eq!(0, root_child1_child2.layout_top());
    assert_float_eq!(30, root_child1_child2.layout_width());
    assert_float_eq!(30, root_child1_child2.layout_height());

    assert_float_eq!(120, root_child1_child3.layout_left());
    assert_float_eq!(50, root_child1_child3.layout_top());
    assert_float_eq!(30, root_child1_child3.layout_width());
    assert_float_eq!(30, root_child1_child3.layout_height());

    assert_float_eq!(70, root_child1_child4.layout_left());
    assert_float_eq!(50, root_child1_child4.layout_top());
    assert_float_eq!(30, root_child1_child4.layout_width());
    assert_float_eq!(30, root_child1_child4.layout_height());

    assert_float_eq!(40, root_child2.layout_left());
    assert_float_eq!(20, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());
}

#[test]
fn align_content_space_evenly_stretch_does_influence_line_box_dim() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(400.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_padding(Edge::Top, 20.0);
    root.set_style_padding(Edge::Bottom, 20.0);
    root.set_style_padding(Edge::Left, 20.0);
    root.set_style_padding(Edge::Right, 20.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(100.0);
    root_child0.set_style_width(100.0);
    root_child0.set_style_margin(Edge::Right, 20.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_direction(FlexDirection::Row);
    root_child1.set_style_flex_wrap(Wrap::Wrap);
    root_child1.set_style_flex_shrink(1.0);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_align_content(Align::Stretch);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = node_new(&config);
    root_child1_child0.set_style_height(30.0);
    root_child1_child0.set_style_width(30.0);
    root_child1_child0.set_style_margin(Edge::Right, 20.0);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = node_new(&config);
    root_child1_child1.set_style_height(30.0);
    root_child1_child1.set_style_width(30.0);
    root_child1_child1.set_style_margin(Edge::Right, 20.0);
    root_child1.insert_child(&root_child1_child1, 1);

    let root_child1_child2 = node_new(&config);
    root_child1_child2.set_style_height(30.0);
    root_child1_child2.set_style_width(30.0);
    root_child1_child2.set_style_margin(Edge::Right, 20.0);
    root_child1.insert_child(&root_child1_child2, 2);

    let root_child1_child3 = node_new(&config);
    root_child1_child3.set_style_height(30.0);
    root_child1_child3.set_style_width(30.0);
    root_child1_child3.set_style_margin(Edge::Right, 20.0);
    root_child1.insert_child(&root_child1_child3, 3);

    let root_child1_child4 = node_new(&config);
    root_child1_child4.set_style_height(30.0);
    root_child1_child4.set_style_width(30.0);
    root_child1_child4.set_style_margin(Edge::Right, 20.0);
    root_child1.insert_child(&root_child1_child4, 4);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(50.0);
    root_child2.set_style_width(50.0);
    root_child2.set_style_margin(Edge::Left, 20.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(400, root.layout_width());
    assert_float_eq!(140, root.layout_height());

    assert_float_eq!(20, root_child0.layout_left());
    assert_float_eq!(20, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(140, root_child1.layout_left());
    assert_float_eq!(20, root_child1.layout_top());
    assert_float_eq!(170, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(30, root_child1_child0.layout_width());
    assert_float_eq!(30, root_child1_child0.layout_height());

    assert_float_eq!(50, root_child1_child1.layout_left());
    assert_float_eq!(0, root_child1_child1.layout_top());
    assert_float_eq!(30, root_child1_child1.layout_width());
    assert_float_eq!(30, root_child1_child1.layout_height());

    assert_float_eq!(100, root_child1_child2.layout_left());
    assert_float_eq!(0, root_child1_child2.layout_top());
    assert_float_eq!(30, root_child1_child2.layout_width());
    assert_float_eq!(30, root_child1_child2.layout_height());

    assert_float_eq!(0, root_child1_child3.layout_left());
    assert_float_eq!(50, root_child1_child3.layout_top());
    assert_float_eq!(30, root_child1_child3.layout_width());
    assert_float_eq!(30, root_child1_child3.layout_height());

    assert_float_eq!(50, root_child1_child4.layout_left());
    assert_float_eq!(50, root_child1_child4.layout_top());
    assert_float_eq!(30, root_child1_child4.layout_width());
    assert_float_eq!(30, root_child1_child4.layout_height());

    assert_float_eq!(330, root_child2.layout_left());
    assert_float_eq!(20, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(400, root.layout_width());
    assert_float_eq!(140, root.layout_height());

    assert_float_eq!(260, root_child0.layout_left());
    assert_float_eq!(20, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(90, root_child1.layout_left());
    assert_float_eq!(20, root_child1.layout_top());
    assert_float_eq!(170, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(120, root_child1_child0.layout_left());
    assert_float_eq!(0, root_child1_child0.layout_top());
    assert_float_eq!(30, root_child1_child0.layout_width());
    assert_float_eq!(30, root_child1_child0.layout_height());

    assert_float_eq!(70, root_child1_child1.layout_left());
    assert_float_eq!(0, root_child1_child1.layout_top());
    assert_float_eq!(30, root_child1_child1.layout_width());
    assert_float_eq!(30, root_child1_child1.layout_height());

    assert_float_eq!(20, root_child1_child2.layout_left());
    assert_float_eq!(0, root_child1_child2.layout_top());
    assert_float_eq!(30, root_child1_child2.layout_width());
    assert_float_eq!(30, root_child1_child2.layout_height());

    assert_float_eq!(120, root_child1_child3.layout_left());
    assert_float_eq!(50, root_child1_child3.layout_top());
    assert_float_eq!(30, root_child1_child3.layout_width());
    assert_float_eq!(30, root_child1_child3.layout_height());

    assert_float_eq!(70, root_child1_child4.layout_left());
    assert_float_eq!(50, root_child1_child4.layout_top());
    assert_float_eq!(30, root_child1_child4.layout_width());
    assert_float_eq!(30, root_child1_child4.layout_height());

    assert_float_eq!(40, root_child2.layout_left());
    assert_float_eq!(20, root_child2.layout_top());
    assert_float_eq!(50, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());
}

#[test]
fn align_content_stretch_and_align_items_flex_end_with_flex_wrap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(300.0);
    root.set_style_height(300.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::Stretch);
    root.set_style_align_items(Align::FlexEnd);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(50.0);
    root_child0.set_style_width(150.0);
    root_child0.set_style_align_self(Align::FlexStart);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(100.0);
    root_child1.set_style_width(120.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(50.0);
    root_child2.set_style_width(120.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(150, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(150, root_child1.layout_left());
    assert_float_eq!(75, root_child1.layout_top());
    assert_float_eq!(120, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(250, root_child2.layout_top());
    assert_float_eq!(120, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(150, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(150, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(75, root_child1.layout_top());
    assert_float_eq!(120, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(180, root_child2.layout_left());
    assert_float_eq!(250, root_child2.layout_top());
    assert_float_eq!(120, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());
}

#[test]
fn align_content_stretch_and_align_items_flex_start_with_flex_wrap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(300.0);
    root.set_style_height(300.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::Stretch);
    root.set_style_align_items(Align::FlexStart);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(50.0);
    root_child0.set_style_width(150.0);
    root_child0.set_style_align_self(Align::FlexEnd);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(100.0);
    root_child1.set_style_width(120.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(50.0);
    root_child2.set_style_width(120.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(125, root_child0.layout_top());
    assert_float_eq!(150, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(150, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(120, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(175, root_child2.layout_top());
    assert_float_eq!(120, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(150, root_child0.layout_left());
    assert_float_eq!(125, root_child0.layout_top());
    assert_float_eq!(150, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(120, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(180, root_child2.layout_left());
    assert_float_eq!(175, root_child2.layout_top());
    assert_float_eq!(120, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());
}

#[test]
fn align_content_stretch_and_align_items_center_with_flex_wrap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(300.0);
    root.set_style_height(300.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::Stretch);
    root.set_style_align_items(Align::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(50.0);
    root_child0.set_style_width(150.0);
    root_child0.set_style_align_self(Align::FlexEnd);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(100.0);
    root_child1.set_style_width(120.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(50.0);
    root_child2.set_style_width(120.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(125, root_child0.layout_top());
    assert_float_eq!(150, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(150, root_child1.layout_left());
    assert_float_eq!(38, root_child1.layout_top());
    assert_float_eq!(120, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(213, root_child2.layout_top());
    assert_float_eq!(120, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(150, root_child0.layout_left());
    assert_float_eq!(125, root_child0.layout_top());
    assert_float_eq!(150, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(38, root_child1.layout_top());
    assert_float_eq!(120, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(180, root_child2.layout_left());
    assert_float_eq!(213, root_child2.layout_top());
    assert_float_eq!(120, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());
}

#[test]
fn align_content_stretch_and_align_items_stretch_with_flex_wrap() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(300.0);
    root.set_style_height(300.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(50.0);
    root_child0.set_style_width(150.0);
    root_child0.set_style_align_self(Align::FlexEnd);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(100.0);
    root_child1.set_style_width(120.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(50.0);
    root_child2.set_style_width(120.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(125, root_child0.layout_top());
    assert_float_eq!(150, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(150, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(120, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(175, root_child2.layout_top());
    assert_float_eq!(120, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(150, root_child0.layout_left());
    assert_float_eq!(125, root_child0.layout_top());
    assert_float_eq!(150, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(120, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    assert_float_eq!(180, root_child2.layout_left());
    assert_float_eq!(175, root_child2.layout_top());
    assert_float_eq!(120, root_child2.layout_width());
    assert_float_eq!(50, root_child2.layout_height());
}
