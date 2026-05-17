//! Ported from `tests/generated/YGFlexWrapTest.cpp` (upstream, generated).

#[macro_use]
mod common;

use yoga::{
    Align, ConfigRef, Direction, Edge, FlexDirection, Justify,
    NodeRef, PositionType, Wrap, YG_UNDEFINED,
};

fn config_new() -> ConfigRef { yoga::config::new_config() }
fn node_new(cfg: &ConfigRef) -> NodeRef { NodeRef::with_config(cfg.clone()) }


#[test]
fn wrap_column() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(30.0);
    root_child0.set_style_width(30.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(30.0);
    root_child1.set_style_width(30.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(30.0);
    root_child2.set_style_width(30.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_height(30.0);
    root_child3.set_style_width(30.0);
    root.insert_child(&root_child3, 3);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(30, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(30, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(30, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(30, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(60, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(30, root_child3.layout_left());
    assert_float_eq!(0, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(30, root_child3.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(30, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(30, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(30, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(30, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(60, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(-30, root_child3.layout_left());
    assert_float_eq!(0, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(30, root_child3.layout_height());
}

#[test]
fn wrap_row() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(30.0);
    root_child0.set_style_width(30.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(30.0);
    root_child1.set_style_width(30.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(30.0);
    root_child2.set_style_width(30.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_height(30.0);
    root_child3.set_style_width(30.0);
    root.insert_child(&root_child3, 3);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(60, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(30, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(30, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(30, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(30, root_child3.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(60, root.layout_height());

    assert_float_eq!(70, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(30, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(30, root_child1.layout_height());

    assert_float_eq!(10, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(70, root_child3.layout_left());
    assert_float_eq!(30, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(30, root_child3.layout_height());
}

#[test]
fn wrap_row_align_items_flex_end() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_items(Align::FlexEnd);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root_child0.set_style_width(30.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(20.0);
    root_child1.set_style_width(30.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(30.0);
    root_child2.set_style_width(30.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_height(30.0);
    root_child3.set_style_width(30.0);
    root.insert_child(&root_child3, 3);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(60, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(20, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(30, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(30, root_child3.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(60, root.layout_height());

    assert_float_eq!(70, root_child0.layout_left());
    assert_float_eq!(20, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(10, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(70, root_child3.layout_left());
    assert_float_eq!(30, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(30, root_child3.layout_height());
}

#[test]
fn wrap_row_align_items_center() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_align_items(Align::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root_child0.set_style_width(30.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(20.0);
    root_child1.set_style_width(30.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(30.0);
    root_child2.set_style_width(30.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_height(30.0);
    root_child3.set_style_width(30.0);
    root.insert_child(&root_child3, 3);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(60, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(5, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(30, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(30, root_child3.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(60, root.layout_height());

    assert_float_eq!(70, root_child0.layout_left());
    assert_float_eq!(10, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(5, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(10, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(70, root_child3.layout_left());
    assert_float_eq!(30, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(30, root_child3.layout_height());
}

#[test]
fn flex_wrap_children_with_min_main_overriding_flex_basis() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_basis(50.0);
    root_child0.set_style_height(50.0);
    root_child0.set_style_min_width(55.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_basis(50.0);
    root_child1.set_style_height(50.0);
    root_child1.set_style_min_width(55.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(55, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(55, root_child1.layout_width());
    assert_float_eq!(50, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(45, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(55, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(45, root_child1.layout_left());
    assert_float_eq!(50, root_child1.layout_top());
    assert_float_eq!(55, root_child1.layout_width());
    assert_float_eq!(50, root_child1.layout_height());
}

#[test]
fn flex_wrap_wrap_to_child_height() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_align_items(Align::FlexStart);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(100.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(100.0);
    root_child0_child0_child0.set_style_width(100.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(100.0);
    root_child1.set_style_height(100.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(100, root_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(100, root_child0_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(100, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(100, root_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(100, root_child0_child0_child0.layout_width());
    assert_float_eq!(100, root_child0_child0_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(100, root_child1.layout_top());
    assert_float_eq!(100, root_child1.layout_width());
    assert_float_eq!(100, root_child1.layout_height());
}

#[test]
fn flex_wrap_align_stretch_fits_one_row() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(150.0);
    root.set_style_height(100.0);
    root.set_style_flex_wrap(Wrap::Wrap);
    root.set_style_flex_direction(FlexDirection::Row);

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
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(150, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(100, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(50, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(50, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(50, root_child1.layout_width());
    assert_float_eq!(0, root_child1.layout_height());
}

#[test]
fn wrap_reverse_row_align_content_flex_start() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::WrapReverse);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root_child0.set_style_width(30.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(20.0);
    root_child1.set_style_width(30.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(30.0);
    root_child2.set_style_width(30.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_height(40.0);
    root_child3.set_style_width(30.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_height(50.0);
    root_child4.set_style_width(30.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(80, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(70, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(60, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(50, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(10, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(40, root_child3.layout_height());

    assert_float_eq!(30, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(30, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(80, root.layout_height());

    assert_float_eq!(70, root_child0.layout_left());
    assert_float_eq!(70, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(60, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(10, root_child2.layout_left());
    assert_float_eq!(50, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(70, root_child3.layout_left());
    assert_float_eq!(10, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(40, root_child3.layout_height());

    assert_float_eq!(40, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(30, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());
}

#[test]
fn wrap_reverse_row_align_content_center() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::WrapReverse);
    root.set_style_align_content(Align::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root_child0.set_style_width(30.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(20.0);
    root_child1.set_style_width(30.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(30.0);
    root_child2.set_style_width(30.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_height(40.0);
    root_child3.set_style_width(30.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_height(50.0);
    root_child4.set_style_width(30.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(80, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(70, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(60, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(50, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(10, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(40, root_child3.layout_height());

    assert_float_eq!(30, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(30, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(80, root.layout_height());

    assert_float_eq!(70, root_child0.layout_left());
    assert_float_eq!(70, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(60, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(10, root_child2.layout_left());
    assert_float_eq!(50, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(70, root_child3.layout_left());
    assert_float_eq!(10, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(40, root_child3.layout_height());

    assert_float_eq!(40, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(30, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());
}

#[test]
fn wrap_reverse_row_single_line_different_size() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(300.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::WrapReverse);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root_child0.set_style_width(30.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(20.0);
    root_child1.set_style_width(30.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(30.0);
    root_child2.set_style_width(30.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_height(40.0);
    root_child3.set_style_width(30.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_height(50.0);
    root_child4.set_style_width(30.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(40, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(30, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(20, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(90, root_child3.layout_left());
    assert_float_eq!(10, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(40, root_child3.layout_height());

    assert_float_eq!(120, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(30, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(270, root_child0.layout_left());
    assert_float_eq!(40, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(240, root_child1.layout_left());
    assert_float_eq!(30, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(210, root_child2.layout_left());
    assert_float_eq!(20, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(180, root_child3.layout_left());
    assert_float_eq!(10, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(40, root_child3.layout_height());

    assert_float_eq!(150, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(30, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());
}

#[test]
fn wrap_reverse_row_align_content_stretch() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::WrapReverse);
    root.set_style_align_content(Align::Stretch);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root_child0.set_style_width(30.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(20.0);
    root_child1.set_style_width(30.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(30.0);
    root_child2.set_style_width(30.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_height(40.0);
    root_child3.set_style_width(30.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_height(50.0);
    root_child4.set_style_width(30.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(80, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(70, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(60, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(50, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(10, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(40, root_child3.layout_height());

    assert_float_eq!(30, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(30, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(80, root.layout_height());

    assert_float_eq!(70, root_child0.layout_left());
    assert_float_eq!(70, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(60, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(10, root_child2.layout_left());
    assert_float_eq!(50, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(70, root_child3.layout_left());
    assert_float_eq!(10, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(40, root_child3.layout_height());

    assert_float_eq!(40, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(30, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());
}

#[test]
fn wrap_reverse_row_align_content_space_around() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::WrapReverse);
    root.set_style_align_content(Align::SpaceAround);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root_child0.set_style_width(30.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(20.0);
    root_child1.set_style_width(30.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(30.0);
    root_child2.set_style_width(30.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_height(40.0);
    root_child3.set_style_width(30.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_height(50.0);
    root_child4.set_style_width(30.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(80, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(70, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(30, root_child1.layout_left());
    assert_float_eq!(60, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(60, root_child2.layout_left());
    assert_float_eq!(50, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(10, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(40, root_child3.layout_height());

    assert_float_eq!(30, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(30, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(80, root.layout_height());

    assert_float_eq!(70, root_child0.layout_left());
    assert_float_eq!(70, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(60, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(10, root_child2.layout_left());
    assert_float_eq!(50, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(70, root_child3.layout_left());
    assert_float_eq!(10, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(40, root_child3.layout_height());

    assert_float_eq!(40, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(30, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());
}

#[test]
fn wrap_reverse_column_fixed_size() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(100.0);
    root.set_style_flex_wrap(Wrap::WrapReverse);
    root.set_style_align_items(Align::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_height(10.0);
    root_child0.set_style_width(30.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_height(20.0);
    root_child1.set_style_width(30.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_height(30.0);
    root_child2.set_style_width(30.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_height(40.0);
    root_child3.set_style_width(30.0);
    root.insert_child(&root_child3, 3);

    let root_child4 = node_new(&config);
    root_child4.set_style_height(50.0);
    root_child4.set_style_width(30.0);
    root.insert_child(&root_child4, 4);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(170, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(170, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(170, root_child2.layout_left());
    assert_float_eq!(30, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(170, root_child3.layout_left());
    assert_float_eq!(60, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(40, root_child3.layout_height());

    assert_float_eq!(140, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(30, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(30, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());

    assert_float_eq!(0, root_child1.layout_left());
    assert_float_eq!(10, root_child1.layout_top());
    assert_float_eq!(30, root_child1.layout_width());
    assert_float_eq!(20, root_child1.layout_height());

    assert_float_eq!(0, root_child2.layout_left());
    assert_float_eq!(30, root_child2.layout_top());
    assert_float_eq!(30, root_child2.layout_width());
    assert_float_eq!(30, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(60, root_child3.layout_top());
    assert_float_eq!(30, root_child3.layout_width());
    assert_float_eq!(40, root_child3.layout_height());

    assert_float_eq!(30, root_child4.layout_left());
    assert_float_eq!(0, root_child4.layout_top());
    assert_float_eq!(30, root_child4.layout_width());
    assert_float_eq!(50, root_child4.layout_height());
}

#[test]
fn wrapped_row_within_align_items_center() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);
    root.set_style_align_items(Align::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(150.0);
    root_child0_child0.set_style_height(80.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(80.0);
    root_child0_child1.set_style_height(80.0);
    root_child0.insert_child(&root_child0_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(160, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(150, root_child0_child0.layout_width());
    assert_float_eq!(80, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(80, root_child0_child1.layout_top());
    assert_float_eq!(80, root_child0_child1.layout_width());
    assert_float_eq!(80, root_child0_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(160, root_child0.layout_height());

    assert_float_eq!(50, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(150, root_child0_child0.layout_width());
    assert_float_eq!(80, root_child0_child0.layout_height());

    assert_float_eq!(120, root_child0_child1.layout_left());
    assert_float_eq!(80, root_child0_child1.layout_top());
    assert_float_eq!(80, root_child0_child1.layout_width());
    assert_float_eq!(80, root_child0_child1.layout_height());
}

#[test]
fn wrapped_row_within_align_items_flex_start() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);
    root.set_style_align_items(Align::FlexStart);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(150.0);
    root_child0_child0.set_style_height(80.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(80.0);
    root_child0_child1.set_style_height(80.0);
    root_child0.insert_child(&root_child0_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(160, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(150, root_child0_child0.layout_width());
    assert_float_eq!(80, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(80, root_child0_child1.layout_top());
    assert_float_eq!(80, root_child0_child1.layout_width());
    assert_float_eq!(80, root_child0_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(160, root_child0.layout_height());

    assert_float_eq!(50, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(150, root_child0_child0.layout_width());
    assert_float_eq!(80, root_child0_child0.layout_height());

    assert_float_eq!(120, root_child0_child1.layout_left());
    assert_float_eq!(80, root_child0_child1.layout_top());
    assert_float_eq!(80, root_child0_child1.layout_width());
    assert_float_eq!(80, root_child0_child1.layout_height());
}

#[test]
fn wrapped_row_within_align_items_flex_end() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);
    root.set_style_align_items(Align::FlexEnd);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(150.0);
    root_child0_child0.set_style_height(80.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_width(80.0);
    root_child0_child1.set_style_height(80.0);
    root_child0.insert_child(&root_child0_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(160, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(150, root_child0_child0.layout_width());
    assert_float_eq!(80, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(80, root_child0_child1.layout_top());
    assert_float_eq!(80, root_child0_child1.layout_width());
    assert_float_eq!(80, root_child0_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(200, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(200, root_child0.layout_width());
    assert_float_eq!(160, root_child0.layout_height());

    assert_float_eq!(50, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(150, root_child0_child0.layout_width());
    assert_float_eq!(80, root_child0_child0.layout_height());

    assert_float_eq!(120, root_child0_child1.layout_left());
    assert_float_eq!(80, root_child0_child1.layout_top());
    assert_float_eq!(80, root_child0_child1.layout_width());
    assert_float_eq!(80, root_child0_child1.layout_height());
}

#[test]
fn wrapped_column_max_height() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(500.0);
    root.set_style_width(700.0);
    root.set_style_align_items(Align::Center);
    root.set_style_justify_content(Justify::Center);
    root.set_style_align_content(Align::Center);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(500.0);
    root_child0.set_style_max_height(200.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(200.0);
    root_child1.set_style_height(200.0);
    root_child1.set_style_margin(Edge::All, 20.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(100.0);
    root_child2.set_style_height(100.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(700, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(250, root_child0.layout_left());
    assert_float_eq!(30, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(200, root_child1.layout_left());
    assert_float_eq!(250, root_child1.layout_top());
    assert_float_eq!(200, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());

    assert_float_eq!(420, root_child2.layout_left());
    assert_float_eq!(200, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(700, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(350, root_child0.layout_left());
    assert_float_eq!(30, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(300, root_child1.layout_left());
    assert_float_eq!(250, root_child1.layout_top());
    assert_float_eq!(200, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());

    assert_float_eq!(180, root_child2.layout_left());
    assert_float_eq!(200, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn wrapped_column_max_height_flex() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(500.0);
    root.set_style_width(700.0);
    root.set_style_align_items(Align::Center);
    root.set_style_justify_content(Justify::Center);
    root.set_style_align_content(Align::Center);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(500.0);
    root_child0.set_style_max_height(200.0);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_shrink(1.0);
    root_child0.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(200.0);
    root_child1.set_style_height(200.0);
    root_child1.set_style_margin(Edge::All, 20.0);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_flex_shrink(1.0);
    root_child1.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(100.0);
    root_child2.set_style_height(100.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(700, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(300, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(180, root_child0.layout_height());

    assert_float_eq!(250, root_child1.layout_left());
    assert_float_eq!(200, root_child1.layout_top());
    assert_float_eq!(200, root_child1.layout_width());
    assert_float_eq!(180, root_child1.layout_height());

    assert_float_eq!(300, root_child2.layout_left());
    assert_float_eq!(400, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(700, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(300, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(180, root_child0.layout_height());

    assert_float_eq!(250, root_child1.layout_left());
    assert_float_eq!(200, root_child1.layout_top());
    assert_float_eq!(200, root_child1.layout_width());
    assert_float_eq!(180, root_child1.layout_height());

    assert_float_eq!(300, root_child2.layout_left());
    assert_float_eq!(400, root_child2.layout_top());
    assert_float_eq!(100, root_child2.layout_width());
    assert_float_eq!(100, root_child2.layout_height());
}

#[test]
fn wrap_nodes_with_content_sizing_overflowing_margin() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(500.0);
    root.set_style_height(500.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root_child0.set_style_width(85.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(40.0);
    root_child0_child0_child0.set_style_width(40.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_margin(Edge::Right, 10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child1_child0 = node_new(&config);
    root_child0_child1_child0.set_style_height(40.0);
    root_child0_child1_child0.set_style_width(40.0);
    root_child0_child1.insert_child(&root_child0_child1_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(85, root_child0.layout_width());
    assert_float_eq!(80, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(40, root_child0_child0.layout_width());
    assert_float_eq!(40, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(40, root_child0_child0_child0.layout_width());
    assert_float_eq!(40, root_child0_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(40, root_child0_child1.layout_top());
    assert_float_eq!(40, root_child0_child1.layout_width());
    assert_float_eq!(40, root_child0_child1.layout_height());

    assert_float_eq!(0, root_child0_child1_child0.layout_left());
    assert_float_eq!(0, root_child0_child1_child0.layout_top());
    assert_float_eq!(40, root_child0_child1_child0.layout_width());
    assert_float_eq!(40, root_child0_child1_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(415, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(85, root_child0.layout_width());
    assert_float_eq!(80, root_child0.layout_height());

    assert_float_eq!(45, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(40, root_child0_child0.layout_width());
    assert_float_eq!(40, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(40, root_child0_child0_child0.layout_width());
    assert_float_eq!(40, root_child0_child0_child0.layout_height());

    assert_float_eq!(35, root_child0_child1.layout_left());
    assert_float_eq!(40, root_child0_child1.layout_top());
    assert_float_eq!(40, root_child0_child1.layout_width());
    assert_float_eq!(40, root_child0_child1.layout_height());

    assert_float_eq!(0, root_child0_child1_child0.layout_left());
    assert_float_eq!(0, root_child0_child1_child0.layout_top());
    assert_float_eq!(40, root_child0_child1_child0.layout_width());
    assert_float_eq!(40, root_child0_child1_child0.layout_height());
}

#[test]
fn wrap_nodes_with_content_sizing_margin_cross() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(500.0);
    root.set_style_height(500.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_flex_wrap(Wrap::Wrap);
    root_child0.set_style_width(70.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_height(40.0);
    root_child0_child0_child0.set_style_width(40.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_margin(Edge::Top, 10.0);
    root_child0.insert_child(&root_child0_child1, 1);

    let root_child0_child1_child0 = node_new(&config);
    root_child0_child1_child0.set_style_height(40.0);
    root_child0_child1_child0.set_style_width(40.0);
    root_child0_child1.insert_child(&root_child0_child1_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(70, root_child0.layout_width());
    assert_float_eq!(90, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(40, root_child0_child0.layout_width());
    assert_float_eq!(40, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(40, root_child0_child0_child0.layout_width());
    assert_float_eq!(40, root_child0_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(50, root_child0_child1.layout_top());
    assert_float_eq!(40, root_child0_child1.layout_width());
    assert_float_eq!(40, root_child0_child1.layout_height());

    assert_float_eq!(0, root_child0_child1_child0.layout_left());
    assert_float_eq!(0, root_child0_child1_child0.layout_top());
    assert_float_eq!(40, root_child0_child1_child0.layout_width());
    assert_float_eq!(40, root_child0_child1_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(430, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(70, root_child0.layout_width());
    assert_float_eq!(90, root_child0.layout_height());

    assert_float_eq!(30, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(40, root_child0_child0.layout_width());
    assert_float_eq!(40, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(40, root_child0_child0_child0.layout_width());
    assert_float_eq!(40, root_child0_child0_child0.layout_height());

    assert_float_eq!(30, root_child0_child1.layout_left());
    assert_float_eq!(50, root_child0_child1.layout_top());
    assert_float_eq!(40, root_child0_child1.layout_width());
    assert_float_eq!(40, root_child0_child1.layout_height());

    assert_float_eq!(0, root_child0_child1_child0.layout_left());
    assert_float_eq!(0, root_child0_child1_child0.layout_top());
    assert_float_eq!(40, root_child0_child1_child0.layout_width());
    assert_float_eq!(40, root_child0_child1_child0.layout_height());
}

#[test]
fn wrap_with_min_cross_axis() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(500.0);
    root.set_style_min_height(500.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);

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
    assert_float_eq!(200, root_child1.layout_top());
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
    assert_float_eq!(200, root_child1.layout_top());
    assert_float_eq!(400, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());
}

#[test]
fn wrap_with_max_cross_axis() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(500.0);
    root.set_style_max_height(500.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);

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
fn nowrap_expands_flexline_box_to_min_cross() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_min_height(400.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_shrink(1.0);
    root_child0.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(0, root.layout_width());
    assert_float_eq!(400, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(400, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(0, root.layout_width());
    assert_float_eq!(400, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(400, root_child0.layout_height());
}

#[test]
fn wrap_does_not_impose_min_cross_onto_single_flexline() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_min_height(400.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_flex_wrap(Wrap::Wrap);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_shrink(1.0);
    root_child0.set_style_flex_basis_percent(0.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(0, root.layout_width());
    assert_float_eq!(400, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(0, root.layout_width());
    assert_float_eq!(400, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());
}
