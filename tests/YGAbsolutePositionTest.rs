//! Ported from `tests/generated/YGAbsolutePositionTest.cpp` (upstream, generated).

#[macro_use]
mod common;

use yoga::{
    Align, ConfigRef, Direction, Edge, FlexDirection, Justify, NodeRef, Overflow, PositionType,
    Wrap, YG_UNDEFINED,
};

fn config_new() -> ConfigRef { yoga::config::new_config() }
fn node_new(cfg: &ConfigRef) -> NodeRef { NodeRef::with_config(cfg.clone()) }


#[test]
fn absolute_layout_width_height_start_top() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root_child0.set_style_height(10.0);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_position(Edge::Start, 10.0);
    root_child0.set_style_position(Edge::Top, 10.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(10.0, root_child0.layout_left());
    assert_float_eq!(10.0, root_child0.layout_top());
    assert_float_eq!(10.0, root_child0.layout_width());
    assert_float_eq!(10.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(80.0, root_child0.layout_left());
    assert_float_eq!(10.0, root_child0.layout_top());
    assert_float_eq!(10.0, root_child0.layout_width());
    assert_float_eq!(10.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_width_height_left_auto_right() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root_child0.set_style_height(10.0);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_position_auto(Edge::Left);
    root_child0.set_style_position(Edge::Right, 10.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(80.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(10.0, root_child0.layout_width());
    assert_float_eq!(10.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(80.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(10.0, root_child0.layout_width());
    assert_float_eq!(10.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_width_height_left_right_auto() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root_child0.set_style_height(10.0);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_position(Edge::Left, 10.0);
    root_child0.set_style_position_auto(Edge::Right);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(10.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(10.0, root_child0.layout_width());
    assert_float_eq!(10.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(10.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(10.0, root_child0.layout_width());
    assert_float_eq!(10.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_width_height_left_auto_right_auto() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root_child0.set_style_height(10.0);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_position_auto(Edge::Left);
    root_child0.set_style_position_auto(Edge::Right);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(10.0, root_child0.layout_width());
    assert_float_eq!(10.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(90.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(10.0, root_child0.layout_width());
    assert_float_eq!(10.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_width_height_end_bottom() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root_child0.set_style_height(10.0);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_position(Edge::End, 10.0);
    root_child0.set_style_position(Edge::Bottom, 10.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(80.0, root_child0.layout_left());
    assert_float_eq!(80.0, root_child0.layout_top());
    assert_float_eq!(10.0, root_child0.layout_width());
    assert_float_eq!(10.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(10.0, root_child0.layout_left());
    assert_float_eq!(80.0, root_child0.layout_top());
    assert_float_eq!(10.0, root_child0.layout_width());
    assert_float_eq!(10.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_start_top_end_bottom() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_position(Edge::Start, 10.0);
    root_child0.set_style_position(Edge::Top, 10.0);
    root_child0.set_style_position(Edge::End, 10.0);
    root_child0.set_style_position(Edge::Bottom, 10.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(10.0, root_child0.layout_left());
    assert_float_eq!(10.0, root_child0.layout_top());
    assert_float_eq!(80.0, root_child0.layout_width());
    assert_float_eq!(80.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(10.0, root_child0.layout_left());
    assert_float_eq!(10.0, root_child0.layout_top());
    assert_float_eq!(80.0, root_child0.layout_width());
    assert_float_eq!(80.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_width_height_start_top_end_bottom() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(10.0);
    root_child0.set_style_height(10.0);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_position(Edge::Start, 10.0);
    root_child0.set_style_position(Edge::Top, 10.0);
    root_child0.set_style_position(Edge::End, 10.0);
    root_child0.set_style_position(Edge::Bottom, 10.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(10.0, root_child0.layout_left());
    assert_float_eq!(10.0, root_child0.layout_top());
    assert_float_eq!(10.0, root_child0.layout_width());
    assert_float_eq!(10.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(80.0, root_child0.layout_left());
    assert_float_eq!(10.0, root_child0.layout_top());
    assert_float_eq!(10.0, root_child0.layout_width());
    assert_float_eq!(10.0, root_child0.layout_height());
}

#[test]
fn do_not_clamp_height_of_absolute_node_to_height_of_its_overflow_hidden_parent() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(50.0);
    root.set_style_width(50.0);
    root.set_style_overflow(Overflow::Hidden);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_position(Edge::Start, 0.0);
    root_child0.set_style_position(Edge::Top, 0.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_height(100.0);
    root_child0.insert_child(&root_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(50.0, root.layout_width());
    assert_float_eq!(50.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(100.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(50.0, root.layout_width());
    assert_float_eq!(50.0, root.layout_height());

    assert_float_eq!(-50.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(100.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(100.0, root_child0_child0.layout_width());
    assert_float_eq!(100.0, root_child0_child0.layout_height());
}

#[test]
fn absolute_layout_within_border() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(100.0);
    root.set_style_border(Edge::All, 10.0);
    root.set_style_margin(Edge::All, 10.0);
    root.set_style_padding(Edge::All, 10.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root_child0.set_style_position(Edge::Left, 0.0);
    root_child0.set_style_position(Edge::Top, 0.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_position_type(PositionType::Absolute);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(50.0);
    root_child1.set_style_position(Edge::Right, 0.0);
    root_child1.set_style_position(Edge::Bottom, 0.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_position_type(PositionType::Absolute);
    root_child2.set_style_width(50.0);
    root_child2.set_style_height(50.0);
    root_child2.set_style_position(Edge::Left, 0.0);
    root_child2.set_style_position(Edge::Top, 0.0);
    root_child2.set_style_margin(Edge::All, 10.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_position_type(PositionType::Absolute);
    root_child3.set_style_width(50.0);
    root_child3.set_style_height(50.0);
    root_child3.set_style_position(Edge::Right, 0.0);
    root_child3.set_style_position(Edge::Bottom, 0.0);
    root_child3.set_style_margin(Edge::All, 10.0);
    root.insert_child(&root_child3, 3);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(10.0, root.layout_left());
    assert_float_eq!(10.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(10.0, root_child0.layout_left());
    assert_float_eq!(10.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    assert_float_eq!(40.0, root_child1.layout_left());
    assert_float_eq!(40.0, root_child1.layout_top());
    assert_float_eq!(50.0, root_child1.layout_width());
    assert_float_eq!(50.0, root_child1.layout_height());

    assert_float_eq!(20.0, root_child2.layout_left());
    assert_float_eq!(20.0, root_child2.layout_top());
    assert_float_eq!(50.0, root_child2.layout_width());
    assert_float_eq!(50.0, root_child2.layout_height());

    assert_float_eq!(30.0, root_child3.layout_left());
    assert_float_eq!(30.0, root_child3.layout_top());
    assert_float_eq!(50.0, root_child3.layout_width());
    assert_float_eq!(50.0, root_child3.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(10.0, root.layout_left());
    assert_float_eq!(10.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(10.0, root_child0.layout_left());
    assert_float_eq!(10.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    assert_float_eq!(40.0, root_child1.layout_left());
    assert_float_eq!(40.0, root_child1.layout_top());
    assert_float_eq!(50.0, root_child1.layout_width());
    assert_float_eq!(50.0, root_child1.layout_height());

    assert_float_eq!(20.0, root_child2.layout_left());
    assert_float_eq!(20.0, root_child2.layout_top());
    assert_float_eq!(50.0, root_child2.layout_width());
    assert_float_eq!(50.0, root_child2.layout_height());

    assert_float_eq!(30.0, root_child3.layout_left());
    assert_float_eq!(30.0, root_child3.layout_top());
    assert_float_eq!(50.0, root_child3.layout_width());
    assert_float_eq!(50.0, root_child3.layout_height());
}

#[test]
fn absolute_layout_align_items_and_justify_content_center() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(110.0);
    root.set_style_flex_grow(1.0);
    root.set_style_align_items(Align::Center);
    root.set_style_justify_content(Justify::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_width(60.0);
    root_child0.set_style_height(40.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(25.0, root_child0.layout_left());
    assert_float_eq!(30.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(25.0, root_child0.layout_left());
    assert_float_eq!(30.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_align_items_and_justify_content_flex_end() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(110.0);
    root.set_style_flex_grow(1.0);
    root.set_style_align_items(Align::FlexEnd);
    root.set_style_justify_content(Justify::FlexEnd);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_width(60.0);
    root_child0.set_style_height(40.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(50.0, root_child0.layout_left());
    assert_float_eq!(60.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(60.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_justify_content_center() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(110.0);
    root.set_style_flex_grow(1.0);
    root.set_style_justify_content(Justify::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_width(60.0);
    root_child0.set_style_height(40.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(30.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(50.0, root_child0.layout_left());
    assert_float_eq!(30.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_align_items_center() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(110.0);
    root.set_style_flex_grow(1.0);
    root.set_style_align_items(Align::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_width(60.0);
    root_child0.set_style_height(40.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(25.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(25.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_align_items_center_on_child_only() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(110.0);
    root.set_style_flex_grow(1.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_width(60.0);
    root_child0.set_style_height(40.0);
    root_child0.set_style_align_self(Align::Center);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(25.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(25.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_align_items_and_justify_content_center_and_top_position() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(110.0);
    root.set_style_flex_grow(1.0);
    root.set_style_align_items(Align::Center);
    root.set_style_justify_content(Justify::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_width(60.0);
    root_child0.set_style_height(40.0);
    root_child0.set_style_position(Edge::Top, 10.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(25.0, root_child0.layout_left());
    assert_float_eq!(10.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(25.0, root_child0.layout_left());
    assert_float_eq!(10.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_align_items_and_justify_content_center_and_bottom_position() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(110.0);
    root.set_style_flex_grow(1.0);
    root.set_style_align_items(Align::Center);
    root.set_style_justify_content(Justify::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_width(60.0);
    root_child0.set_style_height(40.0);
    root_child0.set_style_position(Edge::Bottom, 10.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(25.0, root_child0.layout_left());
    assert_float_eq!(50.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(25.0, root_child0.layout_left());
    assert_float_eq!(50.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_align_items_and_justify_content_center_and_left_position() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(110.0);
    root.set_style_flex_grow(1.0);
    root.set_style_align_items(Align::Center);
    root.set_style_justify_content(Justify::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_width(60.0);
    root_child0.set_style_height(40.0);
    root_child0.set_style_position(Edge::Left, 5.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(5.0, root_child0.layout_left());
    assert_float_eq!(30.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(5.0, root_child0.layout_left());
    assert_float_eq!(30.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_align_items_and_justify_content_center_and_right_position() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(100.0);
    root.set_style_width(110.0);
    root.set_style_flex_grow(1.0);
    root.set_style_align_items(Align::Center);
    root.set_style_justify_content(Justify::Center);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_width(60.0);
    root_child0.set_style_height(40.0);
    root_child0.set_style_position(Edge::Right, 5.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(45.0, root_child0.layout_left());
    assert_float_eq!(30.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(45.0, root_child0.layout_left());
    assert_float_eq!(30.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());
}

#[test]
fn position_root_with_rtl_should_position_withoutdirection() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_height(52.0);
    root.set_style_width(52.0);
    root.set_style_position(Edge::Left, 72.0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(72.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(52.0, root.layout_width());
    assert_float_eq!(52.0, root.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(72.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(52.0, root.layout_width());
    assert_float_eq!(52.0, root.layout_height());
}

#[test]
fn absolute_layout_percentage_bottom_based_on_parent_height() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(200.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_position_percent(Edge::Top, 50.0);
    root_child0.set_style_width(10.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_position_type(PositionType::Absolute);
    root_child1.set_style_position_percent(Edge::Bottom, 50.0);
    root_child1.set_style_width(10.0);
    root_child1.set_style_height(10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_position_type(PositionType::Absolute);
    root_child2.set_style_position_percent(Edge::Top, 10.0);
    root_child2.set_style_width(10.0);
    root_child2.set_style_position_percent(Edge::Bottom, 10.0);
    root.insert_child(&root_child2, 2);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(100.0, root_child0.layout_top());
    assert_float_eq!(10.0, root_child0.layout_width());
    assert_float_eq!(10.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child1.layout_left());
    assert_float_eq!(90.0, root_child1.layout_top());
    assert_float_eq!(10.0, root_child1.layout_width());
    assert_float_eq!(10.0, root_child1.layout_height());

    assert_float_eq!(0.0, root_child2.layout_left());
    assert_float_eq!(20.0, root_child2.layout_top());
    assert_float_eq!(10.0, root_child2.layout_width());
    assert_float_eq!(160.0, root_child2.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(90.0, root_child0.layout_left());
    assert_float_eq!(100.0, root_child0.layout_top());
    assert_float_eq!(10.0, root_child0.layout_width());
    assert_float_eq!(10.0, root_child0.layout_height());

    assert_float_eq!(90.0, root_child1.layout_left());
    assert_float_eq!(90.0, root_child1.layout_top());
    assert_float_eq!(10.0, root_child1.layout_width());
    assert_float_eq!(10.0, root_child1.layout_height());

    assert_float_eq!(90.0, root_child2.layout_left());
    assert_float_eq!(20.0, root_child2.layout_top());
    assert_float_eq!(10.0, root_child2.layout_width());
    assert_float_eq!(160.0, root_child2.layout_height());
}

#[test]
fn absolute_layout_in_wrap_reverse_column_container() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_wrap(Wrap::WrapReverse);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root_child0.set_style_height(20.0);
    root_child0.set_style_position_type(PositionType::Absolute);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(80.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(20.0, root_child0.layout_width());
    assert_float_eq!(20.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(20.0, root_child0.layout_width());
    assert_float_eq!(20.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_in_wrap_reverse_row_container() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_wrap(Wrap::WrapReverse);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root_child0.set_style_height(20.0);
    root_child0.set_style_position_type(PositionType::Absolute);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(80.0, root_child0.layout_top());
    assert_float_eq!(20.0, root_child0.layout_width());
    assert_float_eq!(20.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(80.0, root_child0.layout_left());
    assert_float_eq!(80.0, root_child0.layout_top());
    assert_float_eq!(20.0, root_child0.layout_width());
    assert_float_eq!(20.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_in_wrap_reverse_column_container_flex_end() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_wrap(Wrap::WrapReverse);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root_child0.set_style_height(20.0);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_align_self(Align::FlexEnd);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(20.0, root_child0.layout_width());
    assert_float_eq!(20.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(80.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(20.0, root_child0.layout_width());
    assert_float_eq!(20.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_in_wrap_reverse_row_container_flex_end() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_wrap(Wrap::WrapReverse);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root_child0.set_style_height(20.0);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_align_self(Align::FlexEnd);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(20.0, root_child0.layout_width());
    assert_float_eq!(20.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(80.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(20.0, root_child0.layout_width());
    assert_float_eq!(20.0, root_child0.layout_height());
}

#[test]
fn percent_absolute_position_infinite_height() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(300.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(300.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width_percent(20.0);
    root_child1.set_style_height_percent(20.0);
    root_child1.set_style_position_percent(Edge::Left, 20.0);
    root_child1.set_style_position_percent(Edge::Top, 20.0);
    root_child1.set_style_position_type(PositionType::Absolute);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(300.0, root.layout_width());
    assert_float_eq!(0.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(300.0, root_child0.layout_width());
    assert_float_eq!(0.0, root_child0.layout_height());

    assert_float_eq!(60.0, root_child1.layout_left());
    assert_float_eq!(0.0, root_child1.layout_top());
    assert_float_eq!(60.0, root_child1.layout_width());
    assert_float_eq!(0.0, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(300.0, root.layout_width());
    assert_float_eq!(0.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(300.0, root_child0.layout_width());
    assert_float_eq!(0.0, root_child0.layout_height());

    assert_float_eq!(60.0, root_child1.layout_left());
    assert_float_eq!(0.0, root_child1.layout_top());
    assert_float_eq!(60.0, root_child1.layout_width());
    assert_float_eq!(0.0, root_child1.layout_height());
}

#[test]
fn absolute_layout_percentage_height_based_on_padded_parent() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::Top, 10.0);
    root.set_style_border(Edge::Top, 10.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(100.0);
    root_child0.set_style_height_percent(50.0);
    root_child0.set_style_position_type(PositionType::Absolute);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(20.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(45.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(20.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(45.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_percentage_height_based_on_padded_parent_and_align_items_center() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_align_items(Align::Center);
    root.set_style_justify_content(Justify::Center);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::Top, 20.0);
    root.set_style_padding(Edge::Bottom, 20.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_width(100.0);
    root_child0.set_style_height_percent(50.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(25.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(25.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_padding_left() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);
    root.set_style_padding(Edge::Left, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(100.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(150.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_padding_right() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);
    root.set_style_padding(Edge::Right, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(50.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_padding_top() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);
    root.set_style_padding(Edge::Top, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(100.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(150.0, root_child0.layout_left());
    assert_float_eq!(100.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_padding_bottom() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);
    root.set_style_padding(Edge::Bottom, 100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(150.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());
}

#[test]
fn absolute_layout_padding() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root_child0.set_style_margin(Edge::All, 10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_width(200.0);
    root_child0_child0.set_style_height(200.0);
    root_child0_child0.set_style_padding(Edge::All, 50.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(220.0, root.layout_width());
    assert_float_eq!(220.0, root.layout_height());

    assert_float_eq!(10.0, root_child0.layout_left());
    assert_float_eq!(10.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(220.0, root.layout_width());
    assert_float_eq!(220.0, root.layout_height());

    assert_float_eq!(10.0, root_child0.layout_left());
    assert_float_eq!(10.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0.layout_height());

    assert_float_eq!(100.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn absolute_layout_border() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(200.0);
    root_child0.set_style_height(200.0);
    root_child0.set_style_margin(Edge::All, 10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_width(200.0);
    root_child0_child0.set_style_height(200.0);
    root_child0_child0.set_style_border(Edge::All, 10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_width(50.0);
    root_child0_child0_child0.set_style_height(50.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(220.0, root.layout_width());
    assert_float_eq!(220.0, root.layout_height());

    assert_float_eq!(10.0, root_child0.layout_left());
    assert_float_eq!(10.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0.layout_height());

    assert_float_eq!(10.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(10.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(220.0, root.layout_width());
    assert_float_eq!(220.0, root.layout_height());

    assert_float_eq!(10.0, root_child0.layout_left());
    assert_float_eq!(10.0, root_child0.layout_top());
    assert_float_eq!(200.0, root_child0.layout_width());
    assert_float_eq!(200.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0.layout_height());

    assert_float_eq!(140.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(10.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(50.0, root_child0_child0_child0.layout_height());
}

#[test]
fn absolute_layout_column_reverse_margin_border() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(200.0);
    root.set_style_height(200.0);
    root.set_style_flex_direction(FlexDirection::ColumnReverse);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root_child0.set_style_position(Edge::Left, 5.0);
    root_child0.set_style_position(Edge::Right, 3.0);
    root_child0.set_style_margin(Edge::Right, 4.0);
    root_child0.set_style_margin(Edge::Left, 3.0);
    root_child0.set_style_border(Edge::Right, 7.0);
    root_child0.set_style_border(Edge::Left, 1.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(8.0, root_child0.layout_left());
    assert_float_eq!(150.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(200.0, root.layout_width());
    assert_float_eq!(200.0, root.layout_height());

    assert_float_eq!(143.0, root_child0.layout_left());
    assert_float_eq!(150.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());
}
