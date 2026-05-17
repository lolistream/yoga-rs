//! Ported from `tests/generated/YGAutoTest.cpp` (upstream, generated).

#[macro_use]
mod common;

use yoga::{ConfigRef, Direction, Edge, FlexDirection, NodeRef, PositionType, YG_UNDEFINED};

fn config_new() -> ConfigRef { yoga::config::new_config() }
fn node_new(cfg: &ConfigRef) -> NodeRef { NodeRef::with_config(cfg.clone()) }


#[test]
fn auto_width() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width_auto();
    root.set_style_height(50.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(50.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root_child2.set_style_height(50.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(150.0, root.layout_width());
    assert_float_eq!(50.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    assert_float_eq!(50.0, root_child1.layout_left());
    assert_float_eq!(0.0, root_child1.layout_top());
    assert_float_eq!(50.0, root_child1.layout_width());
    assert_float_eq!(50.0, root_child1.layout_height());

    assert_float_eq!(100.0, root_child2.layout_left());
    assert_float_eq!(0.0, root_child2.layout_top());
    assert_float_eq!(50.0, root_child2.layout_width());
    assert_float_eq!(50.0, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(150.0, root.layout_width());
    assert_float_eq!(50.0, root.layout_height());

    assert_float_eq!(100.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    assert_float_eq!(50.0, root_child1.layout_left());
    assert_float_eq!(0.0, root_child1.layout_top());
    assert_float_eq!(50.0, root_child1.layout_width());
    assert_float_eq!(50.0, root_child1.layout_height());

    assert_float_eq!(0.0, root_child2.layout_left());
    assert_float_eq!(0.0, root_child2.layout_top());
    assert_float_eq!(50.0, root_child2.layout_width());
    assert_float_eq!(50.0, root_child2.layout_height());
}

#[test]
fn auto_height() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(50.0);
    root.set_style_height_auto();

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(50.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root_child2.set_style_height(50.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(50.0, root.layout_width());
    assert_float_eq!(150.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child1.layout_left());
    assert_float_eq!(50.0, root_child1.layout_top());
    assert_float_eq!(50.0, root_child1.layout_width());
    assert_float_eq!(50.0, root_child1.layout_height());

    assert_float_eq!(0.0, root_child2.layout_left());
    assert_float_eq!(100.0, root_child2.layout_top());
    assert_float_eq!(50.0, root_child2.layout_width());
    assert_float_eq!(50.0, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(50.0, root.layout_width());
    assert_float_eq!(150.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child1.layout_left());
    assert_float_eq!(50.0, root_child1.layout_top());
    assert_float_eq!(50.0, root_child1.layout_width());
    assert_float_eq!(50.0, root_child1.layout_height());

    assert_float_eq!(0.0, root_child2.layout_left());
    assert_float_eq!(100.0, root_child2.layout_top());
    assert_float_eq!(50.0, root_child2.layout_width());
    assert_float_eq!(50.0, root_child2.layout_height());
}

#[test]
fn auto_flex_basis() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(50.0);
    root.set_style_flex_basis_auto();

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(50.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(50.0);
    root_child2.set_style_height(50.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(50.0, root.layout_width());
    assert_float_eq!(150.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child1.layout_left());
    assert_float_eq!(50.0, root_child1.layout_top());
    assert_float_eq!(50.0, root_child1.layout_width());
    assert_float_eq!(50.0, root_child1.layout_height());

    assert_float_eq!(0.0, root_child2.layout_left());
    assert_float_eq!(100.0, root_child2.layout_top());
    assert_float_eq!(50.0, root_child2.layout_width());
    assert_float_eq!(50.0, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(50.0, root.layout_width());
    assert_float_eq!(150.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child1.layout_left());
    assert_float_eq!(50.0, root_child1.layout_top());
    assert_float_eq!(50.0, root_child1.layout_width());
    assert_float_eq!(50.0, root_child1.layout_height());

    assert_float_eq!(0.0, root_child2.layout_left());
    assert_float_eq!(100.0, root_child2.layout_top());
    assert_float_eq!(50.0, root_child2.layout_width());
    assert_float_eq!(50.0, root_child2.layout_height());
}

#[test]
fn auto_position() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(50.0);
    root.set_style_height(50.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(25.0);
    root_child0.set_style_height(25.0);
    root_child0.set_style_position_auto(Edge::Right);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(50.0, root.layout_width());
    assert_float_eq!(50.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(25.0, root_child0.layout_width());
    assert_float_eq!(25.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(50.0, root.layout_width());
    assert_float_eq!(50.0, root.layout_height());

    assert_float_eq!(25.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(25.0, root_child0.layout_width());
    assert_float_eq!(25.0, root_child0.layout_height());
}

#[test]
fn auto_margin() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(50.0);
    root.set_style_height(50.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(25.0);
    root_child0.set_style_height(25.0);
    root_child0.set_style_margin_auto(Edge::Left);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(50.0, root.layout_width());
    assert_float_eq!(50.0, root.layout_height());

    assert_float_eq!(25.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(25.0, root_child0.layout_width());
    assert_float_eq!(25.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(50.0, root.layout_width());
    assert_float_eq!(50.0, root.layout_height());

    assert_float_eq!(25.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(25.0, root_child0.layout_width());
    assert_float_eq!(25.0, root_child0.layout_height());
}
