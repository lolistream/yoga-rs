//! Ported from `tests/generated/YGBoxSizingTest.cpp` (upstream, generated).

#[macro_use]
mod common;

use yoga::{
    BoxSizing, ConfigRef, Direction, Edge, FlexDirection, NodeRef, PositionType, YG_UNDEFINED,
};

fn config_new() -> ConfigRef { yoga::config::new_config() }
fn node_new(cfg: &ConfigRef) -> NodeRef { NodeRef::with_config(cfg.clone()) }

#[test]
fn box_sizing_content_box_simple() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::All, 5.0);
    root.set_style_border(Edge::All, 10.0);
    root.set_style_box_sizing(BoxSizing::ContentBox);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(130.0, root.layout_width());
    assert_float_eq!(130.0, root.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(130.0, root.layout_width());
    assert_float_eq!(130.0, root.layout_height());



}

#[test]
fn box_sizing_border_box_simple() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::All, 5.0);
    root.set_style_border(Edge::All, 10.0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());



}

#[test]
fn box_sizing_content_box_percent() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width_percent(50.0);
    root_child0.set_style_height_percent(25.0);
    root_child0.set_style_padding(Edge::All, 4.0);
    root_child0.set_style_border(Edge::All, 16.0);
    root_child0.set_style_box_sizing(BoxSizing::ContentBox);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(90.0, root_child0.layout_width());
    assert_float_eq!(65.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(10.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(90.0, root_child0.layout_width());
    assert_float_eq!(65.0, root_child0.layout_height());



}

#[test]
fn box_sizing_border_box_percent() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width_percent(50.0);
    root_child0.set_style_height_percent(25.0);
    root_child0.set_style_padding(Edge::All, 4.0);
    root_child0.set_style_border(Edge::All, 16.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(50.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());



}

#[test]
fn box_sizing_content_box_absolute() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height_percent(25.0);
    root_child0.set_style_padding(Edge::All, 12.0);
    root_child0.set_style_border(Edge::All, 8.0);
    root_child0.set_style_box_sizing(BoxSizing::ContentBox);
    root_child0.set_style_position_type(PositionType::Absolute);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(40.0, root_child0.layout_width());
    assert_float_eq!(65.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(60.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(40.0, root_child0.layout_width());
    assert_float_eq!(65.0, root_child0.layout_height());



}

#[test]
fn box_sizing_border_box_absolute() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_height_percent(25.0);
    root_child0.set_style_padding(Edge::All, 12.0);
    root_child0.set_style_border(Edge::All, 8.0);
    root_child0.set_style_position_type(PositionType::Absolute);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(40.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(60.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(40.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());



}

#[test]
fn box_sizing_content_box_comtaining_block() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::All, 12.0);
    root.set_style_border(Edge::All, 8.0);
    root.set_style_box_sizing(BoxSizing::ContentBox);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Static);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(50.0);
    root_child0_child0.set_style_height_percent(25.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0.insert_child(&root_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(140.0, root.layout_width());
    assert_float_eq!(140.0, root.layout_height());

    assert_float_eq!(20.0, root_child0.layout_left());
    assert_float_eq!(20.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(0.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0.layout_width());
    assert_float_eq!(31.0, root_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(140.0, root.layout_width());
    assert_float_eq!(140.0, root.layout_height());

    assert_float_eq!(20.0, root_child0.layout_left());
    assert_float_eq!(20.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(0.0, root_child0.layout_height());

    assert_float_eq!(50.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0.layout_width());
    assert_float_eq!(31.0, root_child0_child0.layout_height());



}

#[test]
fn box_sizing_border_box_comtaining_block() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::All, 12.0);
    root.set_style_border(Edge::All, 8.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_position_type(PositionType::Static);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(50.0);
    root_child0_child0.set_style_height_percent(25.0);
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0.insert_child(&root_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(20.0, root_child0.layout_left());
    assert_float_eq!(20.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(0.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0.layout_width());
    assert_float_eq!(21.0, root_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(20.0, root_child0.layout_left());
    assert_float_eq!(20.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(0.0, root_child0.layout_height());

    assert_float_eq!(10.0, root_child0_child0.layout_left());
    assert_float_eq!(0.0, root_child0_child0.layout_top());
    assert_float_eq!(50.0, root_child0_child0.layout_width());
    assert_float_eq!(21.0, root_child0_child0.layout_height());



}

#[test]
fn box_sizing_content_box_padding_only() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::All, 5.0);
    root.set_style_box_sizing(BoxSizing::ContentBox);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(110.0, root.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(110.0, root.layout_height());



}

#[test]
fn box_sizing_content_box_padding_only_percent() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(150.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(75.0);
    root_child0.set_style_padding_percent(Edge::All, 10.0);
    root_child0.set_style_box_sizing(BoxSizing::ContentBox);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(150.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(70.0, root_child0.layout_width());
    assert_float_eq!(95.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(150.0, root.layout_height());

    assert_float_eq!(30.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(70.0, root_child0.layout_width());
    assert_float_eq!(95.0, root_child0.layout_height());



}

#[test]
fn box_sizing_border_box_padding_only() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::All, 5.0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());



}

#[test]
fn box_sizing_border_box_padding_only_percent() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(150.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(75.0);
    root_child0.set_style_padding_percent(Edge::All, 10.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(150.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(75.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(150.0, root.layout_height());

    assert_float_eq!(50.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(75.0, root_child0.layout_height());



}

#[test]
fn box_sizing_content_box_border_only() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_border(Edge::All, 10.0);
    root.set_style_box_sizing(BoxSizing::ContentBox);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(120.0, root.layout_width());
    assert_float_eq!(120.0, root.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(120.0, root.layout_width());
    assert_float_eq!(120.0, root.layout_height());



}

#[test]
fn box_sizing_content_box_border_only_percent() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width_percent(50.0);
    root_child0.set_style_box_sizing(BoxSizing::ContentBox);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(0.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(50.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(0.0, root_child0.layout_height());



}

#[test]
fn box_sizing_border_box_border_only() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_border(Edge::All, 10.0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());



}

#[test]
fn box_sizing_border_box_border_only_percent() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width_percent(50.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(0.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(50.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(0.0, root_child0.layout_height());



}

#[test]
fn box_sizing_content_box_no_padding_no_border() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_box_sizing(BoxSizing::ContentBox);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());



}

#[test]
fn box_sizing_border_box_no_padding_no_border() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());



}

#[test]
fn box_sizing_content_box_children() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::All, 5.0);
    root.set_style_border(Edge::All, 10.0);
    root.set_style_box_sizing(BoxSizing::ContentBox);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(25.0);
    root_child0.set_style_height(25.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(25.0);
    root_child1.set_style_height(25.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(25.0);
    root_child2.set_style_height(25.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(25.0);
    root_child3.set_style_height(25.0);
    root.insert_child(&root_child3, 3);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(130.0, root.layout_width());
    assert_float_eq!(130.0, root.layout_height());

    assert_float_eq!(15.0, root_child0.layout_left());
    assert_float_eq!(15.0, root_child0.layout_top());
    assert_float_eq!(25.0, root_child0.layout_width());
    assert_float_eq!(25.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child1.layout_left());
    assert_float_eq!(40.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());

    assert_float_eq!(15.0, root_child2.layout_left());
    assert_float_eq!(65.0, root_child2.layout_top());
    assert_float_eq!(25.0, root_child2.layout_width());
    assert_float_eq!(25.0, root_child2.layout_height());

    assert_float_eq!(15.0, root_child3.layout_left());
    assert_float_eq!(90.0, root_child3.layout_top());
    assert_float_eq!(25.0, root_child3.layout_width());
    assert_float_eq!(25.0, root_child3.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(130.0, root.layout_width());
    assert_float_eq!(130.0, root.layout_height());

    assert_float_eq!(90.0, root_child0.layout_left());
    assert_float_eq!(15.0, root_child0.layout_top());
    assert_float_eq!(25.0, root_child0.layout_width());
    assert_float_eq!(25.0, root_child0.layout_height());

    assert_float_eq!(90.0, root_child1.layout_left());
    assert_float_eq!(40.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());

    assert_float_eq!(90.0, root_child2.layout_left());
    assert_float_eq!(65.0, root_child2.layout_top());
    assert_float_eq!(25.0, root_child2.layout_width());
    assert_float_eq!(25.0, root_child2.layout_height());

    assert_float_eq!(90.0, root_child3.layout_left());
    assert_float_eq!(90.0, root_child3.layout_top());
    assert_float_eq!(25.0, root_child3.layout_width());
    assert_float_eq!(25.0, root_child3.layout_height());



}

#[test]
fn box_sizing_border_box_children() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::All, 5.0);
    root.set_style_border(Edge::All, 10.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(25.0);
    root_child0.set_style_height(25.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(25.0);
    root_child1.set_style_height(25.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(25.0);
    root_child2.set_style_height(25.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(25.0);
    root_child3.set_style_height(25.0);
    root.insert_child(&root_child3, 3);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(15.0, root_child0.layout_left());
    assert_float_eq!(15.0, root_child0.layout_top());
    assert_float_eq!(25.0, root_child0.layout_width());
    assert_float_eq!(25.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child1.layout_left());
    assert_float_eq!(40.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());

    assert_float_eq!(15.0, root_child2.layout_left());
    assert_float_eq!(65.0, root_child2.layout_top());
    assert_float_eq!(25.0, root_child2.layout_width());
    assert_float_eq!(25.0, root_child2.layout_height());

    assert_float_eq!(15.0, root_child3.layout_left());
    assert_float_eq!(90.0, root_child3.layout_top());
    assert_float_eq!(25.0, root_child3.layout_width());
    assert_float_eq!(25.0, root_child3.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(60.0, root_child0.layout_left());
    assert_float_eq!(15.0, root_child0.layout_top());
    assert_float_eq!(25.0, root_child0.layout_width());
    assert_float_eq!(25.0, root_child0.layout_height());

    assert_float_eq!(60.0, root_child1.layout_left());
    assert_float_eq!(40.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());

    assert_float_eq!(60.0, root_child2.layout_left());
    assert_float_eq!(65.0, root_child2.layout_top());
    assert_float_eq!(25.0, root_child2.layout_width());
    assert_float_eq!(25.0, root_child2.layout_height());

    assert_float_eq!(60.0, root_child3.layout_left());
    assert_float_eq!(90.0, root_child3.layout_top());
    assert_float_eq!(25.0, root_child3.layout_width());
    assert_float_eq!(25.0, root_child3.layout_height());



}

#[test]
fn box_sizing_content_box_siblings() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(25.0);
    root_child0.set_style_height(25.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(25.0);
    root_child1.set_style_height(25.0);
    root_child1.set_style_box_sizing(BoxSizing::ContentBox);
    root_child1.set_style_padding(Edge::All, 10.0);
    root_child1.set_style_border(Edge::All, 10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(25.0);
    root_child2.set_style_height(25.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(25.0);
    root_child3.set_style_height(25.0);
    root.insert_child(&root_child3, 3);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(25.0, root_child0.layout_width());
    assert_float_eq!(25.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child1.layout_left());
    assert_float_eq!(25.0, root_child1.layout_top());
    assert_float_eq!(65.0, root_child1.layout_width());
    assert_float_eq!(65.0, root_child1.layout_height());

    assert_float_eq!(0.0, root_child2.layout_left());
    assert_float_eq!(90.0, root_child2.layout_top());
    assert_float_eq!(25.0, root_child2.layout_width());
    assert_float_eq!(25.0, root_child2.layout_height());

    assert_float_eq!(0.0, root_child3.layout_left());
    assert_float_eq!(115.0, root_child3.layout_top());
    assert_float_eq!(25.0, root_child3.layout_width());
    assert_float_eq!(25.0, root_child3.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(75.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(25.0, root_child0.layout_width());
    assert_float_eq!(25.0, root_child0.layout_height());

    assert_float_eq!(35.0, root_child1.layout_left());
    assert_float_eq!(25.0, root_child1.layout_top());
    assert_float_eq!(65.0, root_child1.layout_width());
    assert_float_eq!(65.0, root_child1.layout_height());

    assert_float_eq!(75.0, root_child2.layout_left());
    assert_float_eq!(90.0, root_child2.layout_top());
    assert_float_eq!(25.0, root_child2.layout_width());
    assert_float_eq!(25.0, root_child2.layout_height());

    assert_float_eq!(75.0, root_child3.layout_left());
    assert_float_eq!(115.0, root_child3.layout_top());
    assert_float_eq!(25.0, root_child3.layout_width());
    assert_float_eq!(25.0, root_child3.layout_height());



}

#[test]
fn box_sizing_border_box_siblings() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(25.0);
    root_child0.set_style_height(25.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(25.0);
    root_child1.set_style_height(25.0);
    root_child1.set_style_padding(Edge::All, 10.0);
    root_child1.set_style_border(Edge::All, 10.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = node_new(&config);
    root_child2.set_style_width(25.0);
    root_child2.set_style_height(25.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = node_new(&config);
    root_child3.set_style_width(25.0);
    root_child3.set_style_height(25.0);
    root.insert_child(&root_child3, 3);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(25.0, root_child0.layout_width());
    assert_float_eq!(25.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child1.layout_left());
    assert_float_eq!(25.0, root_child1.layout_top());
    assert_float_eq!(40.0, root_child1.layout_width());
    assert_float_eq!(40.0, root_child1.layout_height());

    assert_float_eq!(0.0, root_child2.layout_left());
    assert_float_eq!(65.0, root_child2.layout_top());
    assert_float_eq!(25.0, root_child2.layout_width());
    assert_float_eq!(25.0, root_child2.layout_height());

    assert_float_eq!(0.0, root_child3.layout_left());
    assert_float_eq!(90.0, root_child3.layout_top());
    assert_float_eq!(25.0, root_child3.layout_width());
    assert_float_eq!(25.0, root_child3.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(75.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(25.0, root_child0.layout_width());
    assert_float_eq!(25.0, root_child0.layout_height());

    assert_float_eq!(60.0, root_child1.layout_left());
    assert_float_eq!(25.0, root_child1.layout_top());
    assert_float_eq!(40.0, root_child1.layout_width());
    assert_float_eq!(40.0, root_child1.layout_height());

    assert_float_eq!(75.0, root_child2.layout_left());
    assert_float_eq!(65.0, root_child2.layout_top());
    assert_float_eq!(25.0, root_child2.layout_width());
    assert_float_eq!(25.0, root_child2.layout_height());

    assert_float_eq!(75.0, root_child3.layout_left());
    assert_float_eq!(90.0, root_child3.layout_top());
    assert_float_eq!(25.0, root_child3.layout_width());
    assert_float_eq!(25.0, root_child3.layout_height());



}

#[test]
fn box_sizing_content_box_max_width() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_max_width(50.0);
    root_child0.set_style_height(25.0);
    root_child0.set_style_box_sizing(BoxSizing::ContentBox);
    root_child0.set_style_padding(Edge::All, 5.0);
    root_child0.set_style_border(Edge::All, 15.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(25.0);
    root_child1.set_style_height(25.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(90.0, root_child0.layout_width());
    assert_float_eq!(65.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child1.layout_left());
    assert_float_eq!(65.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(10.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(90.0, root_child0.layout_width());
    assert_float_eq!(65.0, root_child0.layout_height());

    assert_float_eq!(75.0, root_child1.layout_left());
    assert_float_eq!(65.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());



}

#[test]
fn box_sizing_border_box_max_width() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_max_width(50.0);
    root_child0.set_style_height(25.0);
    root_child0.set_style_padding(Edge::All, 5.0);
    root_child0.set_style_border(Edge::All, 15.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(25.0);
    root_child1.set_style_height(25.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child1.layout_left());
    assert_float_eq!(40.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(50.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    assert_float_eq!(75.0, root_child1.layout_left());
    assert_float_eq!(40.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());



}

#[test]
fn box_sizing_content_box_max_height() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_max_height(50.0);
    root_child0.set_style_box_sizing(BoxSizing::ContentBox);
    root_child0.set_style_padding(Edge::All, 5.0);
    root_child0.set_style_border(Edge::All, 15.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(25.0);
    root_child1.set_style_height(25.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(90.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child1.layout_left());
    assert_float_eq!(40.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(10.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(90.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    assert_float_eq!(75.0, root_child1.layout_left());
    assert_float_eq!(40.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());



}

#[test]
fn box_sizing_border_box_max_height() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_max_height(50.0);
    root_child0.set_style_padding(Edge::All, 5.0);
    root_child0.set_style_border(Edge::All, 15.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(25.0);
    root_child1.set_style_height(25.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child1.layout_left());
    assert_float_eq!(40.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(50.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    assert_float_eq!(75.0, root_child1.layout_left());
    assert_float_eq!(40.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());



}

#[test]
fn box_sizing_content_box_min_width() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_min_width(50.0);
    root_child0.set_style_height(25.0);
    root_child0.set_style_box_sizing(BoxSizing::ContentBox);
    root_child0.set_style_padding(Edge::All, 5.0);
    root_child0.set_style_border(Edge::All, 15.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(25.0);
    root_child1.set_style_height(25.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(65.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child1.layout_left());
    assert_float_eq!(65.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(65.0, root_child0.layout_height());

    assert_float_eq!(75.0, root_child1.layout_left());
    assert_float_eq!(65.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());



}

#[test]
fn box_sizing_border_box_min_width() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_min_width(50.0);
    root_child0.set_style_height(25.0);
    root_child0.set_style_padding(Edge::All, 5.0);
    root_child0.set_style_border(Edge::All, 15.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(25.0);
    root_child1.set_style_height(25.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child1.layout_left());
    assert_float_eq!(40.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    assert_float_eq!(75.0, root_child1.layout_left());
    assert_float_eq!(40.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());



}

#[test]
fn box_sizing_content_box_min_height() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_min_height(50.0);
    root_child0.set_style_box_sizing(BoxSizing::ContentBox);
    root_child0.set_style_padding(Edge::All, 5.0);
    root_child0.set_style_border(Edge::All, 15.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(25.0);
    root_child1.set_style_height(25.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(90.0, root_child0.layout_width());
    assert_float_eq!(90.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child1.layout_left());
    assert_float_eq!(90.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(10.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(90.0, root_child0.layout_width());
    assert_float_eq!(90.0, root_child0.layout_height());

    assert_float_eq!(75.0, root_child1.layout_left());
    assert_float_eq!(90.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());



}

#[test]
fn box_sizing_border_box_min_height() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_min_height(50.0);
    root_child0.set_style_padding(Edge::All, 5.0);
    root_child0.set_style_border(Edge::All, 15.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(25.0);
    root_child1.set_style_height(25.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child1.layout_left());
    assert_float_eq!(50.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(50.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    assert_float_eq!(75.0, root_child1.layout_left());
    assert_float_eq!(50.0, root_child1.layout_top());
    assert_float_eq!(25.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());



}

#[test]
fn box_sizing_content_box_no_height_no_width() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_box_sizing(BoxSizing::ContentBox);
    root_child0.set_style_padding(Edge::All, 2.0);
    root_child0.set_style_border(Edge::All, 7.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(18.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(18.0, root_child0.layout_height());



}

#[test]
fn box_sizing_border_box_no_height_no_width() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_padding(Edge::All, 2.0);
    root_child0.set_style_border(Edge::All, 7.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(18.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(18.0, root_child0.layout_height());



}

#[test]
fn box_sizing_content_box_nested() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_box_sizing(BoxSizing::ContentBox);
    root.set_style_padding(Edge::All, 15.0);
    root.set_style_border(Edge::All, 3.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root_child0.set_style_height(20.0);
    root_child0.set_style_box_sizing(BoxSizing::ContentBox);
    root_child0.set_style_padding(Edge::All, 2.0);
    root_child0.set_style_border(Edge::All, 7.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(5.0);
    root_child0_child0.set_style_box_sizing(BoxSizing::ContentBox);
    root_child0_child0.set_style_padding(Edge::All, 1.0);
    root_child0_child0.set_style_border(Edge::All, 2.0);
    root_child0.insert_child(&root_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(136.0, root.layout_width());
    assert_float_eq!(136.0, root.layout_height());

    assert_float_eq!(18.0, root_child0.layout_left());
    assert_float_eq!(18.0, root_child0.layout_top());
    assert_float_eq!(38.0, root_child0.layout_width());
    assert_float_eq!(38.0, root_child0.layout_height());

    assert_float_eq!(9.0, root_child0_child0.layout_left());
    assert_float_eq!(9.0, root_child0_child0.layout_top());
    assert_float_eq!(16.0, root_child0_child0.layout_width());
    assert_float_eq!(11.0, root_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(136.0, root.layout_width());
    assert_float_eq!(136.0, root.layout_height());

    assert_float_eq!(80.0, root_child0.layout_left());
    assert_float_eq!(18.0, root_child0.layout_top());
    assert_float_eq!(38.0, root_child0.layout_width());
    assert_float_eq!(38.0, root_child0.layout_height());

    assert_float_eq!(13.0, root_child0_child0.layout_left());
    assert_float_eq!(9.0, root_child0_child0.layout_top());
    assert_float_eq!(16.0, root_child0_child0.layout_width());
    assert_float_eq!(11.0, root_child0_child0.layout_height());



}

#[test]
fn box_sizing_border_box_nested() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::All, 15.0);
    root.set_style_border(Edge::All, 3.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(20.0);
    root_child0.set_style_height(20.0);
    root_child0.set_style_padding(Edge::All, 2.0);
    root_child0.set_style_border(Edge::All, 7.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(10.0);
    root_child0_child0.set_style_height(5.0);
    root_child0_child0.set_style_padding(Edge::All, 1.0);
    root_child0_child0.set_style_border(Edge::All, 2.0);
    root_child0.insert_child(&root_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(18.0, root_child0.layout_left());
    assert_float_eq!(18.0, root_child0.layout_top());
    assert_float_eq!(20.0, root_child0.layout_width());
    assert_float_eq!(20.0, root_child0.layout_height());

    assert_float_eq!(9.0, root_child0_child0.layout_left());
    assert_float_eq!(9.0, root_child0_child0.layout_top());
    assert_float_eq!(10.0, root_child0_child0.layout_width());
    assert_float_eq!(6.0, root_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(62.0, root_child0.layout_left());
    assert_float_eq!(18.0, root_child0.layout_top());
    assert_float_eq!(20.0, root_child0.layout_width());
    assert_float_eq!(20.0, root_child0.layout_height());

    assert_float_eq!(1.0, root_child0_child0.layout_left());
    assert_float_eq!(9.0, root_child0_child0.layout_top());
    assert_float_eq!(10.0, root_child0_child0.layout_width());
    assert_float_eq!(6.0, root_child0_child0.layout_height());



}

#[test]
fn box_sizing_content_box_nested_alternating() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_box_sizing(BoxSizing::ContentBox);
    root.set_style_padding(Edge::All, 3.0);
    root.set_style_border(Edge::All, 2.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(40.0);
    root_child0.set_style_height(40.0);
    root_child0.set_style_padding(Edge::All, 8.0);
    root_child0.set_style_border(Edge::All, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(20.0);
    root_child0_child0.set_style_height(25.0);
    root_child0_child0.set_style_box_sizing(BoxSizing::ContentBox);
    root_child0_child0.set_style_padding(Edge::All, 3.0);
    root_child0_child0.set_style_border(Edge::All, 6.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_width(10.0);
    root_child0_child0_child0.set_style_height(5.0);
    root_child0_child0_child0.set_style_padding(Edge::All, 1.0);
    root_child0_child0_child0.set_style_border(Edge::All, 1.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(110.0, root.layout_height());

    assert_float_eq!(5.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(40.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    assert_float_eq!(10.0, root_child0_child0.layout_left());
    assert_float_eq!(10.0, root_child0_child0.layout_top());
    assert_float_eq!(38.0, root_child0_child0.layout_width());
    assert_float_eq!(43.0, root_child0_child0.layout_height());

    assert_float_eq!(9.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(9.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(10.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(5.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(110.0, root.layout_width());
    assert_float_eq!(110.0, root.layout_height());

    assert_float_eq!(65.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(40.0, root_child0.layout_width());
    assert_float_eq!(40.0, root_child0.layout_height());

    assert_float_eq!(-8.0, root_child0_child0.layout_left());
    assert_float_eq!(10.0, root_child0_child0.layout_top());
    assert_float_eq!(38.0, root_child0_child0.layout_width());
    assert_float_eq!(43.0, root_child0_child0.layout_height());

    assert_float_eq!(19.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(9.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(10.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(5.0, root_child0_child0_child0.layout_height());



}

#[test]
fn box_sizing_border_box_nested_alternating() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::All, 3.0);
    root.set_style_border(Edge::All, 2.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(40.0);
    root_child0.set_style_height(40.0);
    root_child0.set_style_box_sizing(BoxSizing::ContentBox);
    root_child0.set_style_padding(Edge::All, 8.0);
    root_child0.set_style_border(Edge::All, 2.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_width(20.0);
    root_child0_child0.set_style_height(25.0);
    root_child0_child0.set_style_padding(Edge::All, 3.0);
    root_child0_child0.set_style_border(Edge::All, 6.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_width(10.0);
    root_child0_child0_child0.set_style_height(5.0);
    root_child0_child0_child0.set_style_box_sizing(BoxSizing::ContentBox);
    root_child0_child0_child0.set_style_padding(Edge::All, 1.0);
    root_child0_child0_child0.set_style_border(Edge::All, 1.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(5.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(60.0, root_child0.layout_height());

    assert_float_eq!(10.0, root_child0_child0.layout_left());
    assert_float_eq!(10.0, root_child0_child0.layout_top());
    assert_float_eq!(20.0, root_child0_child0.layout_width());
    assert_float_eq!(25.0, root_child0_child0.layout_height());

    assert_float_eq!(9.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(9.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(14.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(9.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(35.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(60.0, root_child0.layout_width());
    assert_float_eq!(60.0, root_child0.layout_height());

    assert_float_eq!(30.0, root_child0_child0.layout_left());
    assert_float_eq!(10.0, root_child0_child0.layout_top());
    assert_float_eq!(20.0, root_child0_child0.layout_width());
    assert_float_eq!(25.0, root_child0_child0.layout_height());

    assert_float_eq!(-3.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(9.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(14.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(9.0, root_child0_child0_child0.layout_height());



}

#[test]
fn box_sizing_content_box_flex_basis_row() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_basis(50.0);
    root_child0.set_style_height(25.0);
    root_child0.set_style_padding(Edge::All, 5.0);
    root_child0.set_style_border(Edge::All, 10.0);
    root_child0.set_style_box_sizing(BoxSizing::ContentBox);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(80, root_child0.layout_width());
    assert_float_eq!(55, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(20, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(80, root_child0.layout_width());
    assert_float_eq!(55, root_child0.layout_height());
}

#[test]
fn box_sizing_border_box_flex_basis_row() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_basis(50.0);
    root_child0.set_style_height(25.0);
    root_child0.set_style_padding(Edge::All, 5.0);
    root_child0.set_style_border(Edge::All, 10.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(30.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(50.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(30.0, root_child0.layout_height());



}

#[test]
fn box_sizing_content_box_flex_basis_column() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_basis(50.0);
    root_child0.set_style_height(25.0);
    root_child0.set_style_padding(Edge::All, 5.0);
    root_child0.set_style_border(Edge::All, 10.0);
    root_child0.set_style_box_sizing(BoxSizing::ContentBox);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(80, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(80, root_child0.layout_height());
}

#[test]
fn box_sizing_border_box_flex_basis_column() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_basis(50.0);
    root_child0.set_style_height(25.0);
    root_child0.set_style_padding(Edge::All, 5.0);
    root_child0.set_style_border(Edge::All, 10.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());



}

#[test]
fn box_sizing_content_box_padding_start() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::Start, 5.0);
    root.set_style_box_sizing(BoxSizing::ContentBox);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(105.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(105.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());



}

#[test]
fn box_sizing_border_box_padding_start() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::Start, 5.0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());



}

#[test]
fn box_sizing_content_box_padding_end() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::End, 5.0);
    root.set_style_box_sizing(BoxSizing::ContentBox);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(105.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(105.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());



}

#[test]
fn box_sizing_border_box_padding_end() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding(Edge::End, 5.0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());



}

#[test]
fn box_sizing_content_box_border_start() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_border(Edge::Start, 5.0);
    root.set_style_box_sizing(BoxSizing::ContentBox);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(105.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(105.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());



}

#[test]
fn box_sizing_border_box_border_start() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_border(Edge::Start, 5.0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());



}

#[test]
fn box_sizing_content_box_border_end() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_border(Edge::End, 5.0);
    root.set_style_box_sizing(BoxSizing::ContentBox);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(105.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(105.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());



}

#[test]
fn box_sizing_border_box_border_end() {

    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_border(Edge::End, 5.0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());



}
