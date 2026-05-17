//! Ported from `tests/generated/YGAndroidNewsFeed.cpp` (upstream, generated).

#[macro_use]
mod common;

use yoga::{Align, ConfigRef, Direction, Edge, FlexDirection, NodeRef, PositionType, YG_UNDEFINED};

fn config_new() -> ConfigRef { yoga::config::new_config() }
fn node_new(cfg: &ConfigRef) -> NodeRef { NodeRef::with_config(cfg.clone()) }

#[test]
fn android_news_feed() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_align_content(Align::Stretch);
    root.set_style_width(1080.0);

    let root_child0 = node_new(&config);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_align_content(Align::Stretch);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_align_content(Align::Stretch);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0_child0_child0_child0.set_style_align_items(Align::FlexStart);
    root_child0_child0_child0_child0.set_style_align_content(Align::Stretch);
    root_child0_child0_child0_child0.set_style_margin(Edge::Top, 24.0);
    root_child0_child0_child0_child0.set_style_margin(Edge::Start, 36.0);
    root_child0_child0_child0.insert_child(&root_child0_child0_child0_child0, 0);

    let root_child0_child0_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0_child0_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0_child0_child0_child0_child0.set_style_align_content(Align::Stretch);
    root_child0_child0_child0_child0.insert_child(&root_child0_child0_child0_child0_child0, 0);

    let root_child0_child0_child0_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0_child0_child0_child0.set_style_align_content(Align::Stretch);
    root_child0_child0_child0_child0_child0_child0.set_style_width(120.0);
    root_child0_child0_child0_child0_child0_child0.set_style_height(120.0);
    root_child0_child0_child0_child0_child0.insert_child(&root_child0_child0_child0_child0_child0_child0, 0);

    let root_child0_child0_child0_child0_child1 = node_new(&config);
    root_child0_child0_child0_child0_child1.set_style_align_content(Align::Stretch);
    root_child0_child0_child0_child0_child1.set_style_flex_shrink(1.0);
    root_child0_child0_child0_child0_child1.set_style_margin(Edge::Right, 36.0);
    root_child0_child0_child0_child0_child1.set_style_padding(Edge::Left, 36.0);
    root_child0_child0_child0_child0_child1.set_style_padding(Edge::Top, 21.0);
    root_child0_child0_child0_child0_child1.set_style_padding(Edge::Right, 36.0);
    root_child0_child0_child0_child0_child1.set_style_padding(Edge::Bottom, 18.0);
    root_child0_child0_child0_child0.insert_child(&root_child0_child0_child0_child0_child1, 1);

    let root_child0_child0_child0_child0_child1_child0 = node_new(&config);
    root_child0_child0_child0_child0_child1_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0_child0_child0_child0_child1_child0.set_style_align_content(Align::Stretch);
    root_child0_child0_child0_child0_child1_child0.set_style_flex_shrink(1.0);
    root_child0_child0_child0_child0_child1.insert_child(&root_child0_child0_child0_child0_child1_child0, 0);

    let root_child0_child0_child0_child0_child1_child1 = node_new(&config);
    root_child0_child0_child0_child0_child1_child1.set_style_align_content(Align::Stretch);
    root_child0_child0_child0_child0_child1_child1.set_style_flex_shrink(1.0);
    root_child0_child0_child0_child0_child1.insert_child(&root_child0_child0_child0_child0_child1_child1, 1);

    let root_child0_child0_child1 = node_new(&config);
    root_child0_child0_child1.set_style_align_content(Align::Stretch);
    root_child0_child0.insert_child(&root_child0_child0_child1, 1);

    let root_child0_child0_child1_child0 = node_new(&config);
    root_child0_child0_child1_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0_child0_child1_child0.set_style_align_items(Align::FlexStart);
    root_child0_child0_child1_child0.set_style_align_content(Align::Stretch);
    root_child0_child0_child1_child0.set_style_margin(Edge::Top, 24.0);
    root_child0_child0_child1_child0.set_style_margin(Edge::Start, 174.0);
    root_child0_child0_child1.insert_child(&root_child0_child0_child1_child0, 0);

    let root_child0_child0_child1_child0_child0 = node_new(&config);
    root_child0_child0_child1_child0_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0_child0_child1_child0_child0.set_style_align_content(Align::Stretch);
    root_child0_child0_child1_child0.insert_child(&root_child0_child0_child1_child0_child0, 0);

    let root_child0_child0_child1_child0_child0_child0 = node_new(&config);
    root_child0_child0_child1_child0_child0_child0.set_style_align_content(Align::Stretch);
    root_child0_child0_child1_child0_child0_child0.set_style_width(72.0);
    root_child0_child0_child1_child0_child0_child0.set_style_height(72.0);
    root_child0_child0_child1_child0_child0.insert_child(&root_child0_child0_child1_child0_child0_child0, 0);

    let root_child0_child0_child1_child0_child1 = node_new(&config);
    root_child0_child0_child1_child0_child1.set_style_align_content(Align::Stretch);
    root_child0_child0_child1_child0_child1.set_style_flex_shrink(1.0);
    root_child0_child0_child1_child0_child1.set_style_margin(Edge::Right, 36.0);
    root_child0_child0_child1_child0_child1.set_style_padding(Edge::Left, 36.0);
    root_child0_child0_child1_child0_child1.set_style_padding(Edge::Top, 21.0);
    root_child0_child0_child1_child0_child1.set_style_padding(Edge::Right, 36.0);
    root_child0_child0_child1_child0_child1.set_style_padding(Edge::Bottom, 18.0);
    root_child0_child0_child1_child0.insert_child(&root_child0_child0_child1_child0_child1, 1);

    let root_child0_child0_child1_child0_child1_child0 = node_new(&config);
    root_child0_child0_child1_child0_child1_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0_child0_child1_child0_child1_child0.set_style_align_content(Align::Stretch);
    root_child0_child0_child1_child0_child1_child0.set_style_flex_shrink(1.0);
    root_child0_child0_child1_child0_child1.insert_child(&root_child0_child0_child1_child0_child1_child0, 0);

    let root_child0_child0_child1_child0_child1_child1 = node_new(&config);
    root_child0_child0_child1_child0_child1_child1.set_style_align_content(Align::Stretch);
    root_child0_child0_child1_child0_child1_child1.set_style_flex_shrink(1.0);
    root_child0_child0_child1_child0_child1.insert_child(&root_child0_child0_child1_child0_child1_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(1080, root.layout_width());
    assert_float_eq!(240, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(1080, root_child0.layout_width());
    assert_float_eq!(240, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(1080, root_child0_child0.layout_width());
    assert_float_eq!(240, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(1080, root_child0_child0_child0.layout_width());
    assert_float_eq!(144, root_child0_child0_child0.layout_height());

    assert_float_eq!(36, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(24, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(1044, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(120, root_child0_child0_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0_child0_child0.layout_top());
    assert_float_eq!(120, root_child0_child0_child0_child0_child0.layout_width());
    assert_float_eq!(120, root_child0_child0_child0_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0_child0_child0_child0.layout_top());
    assert_float_eq!(120, root_child0_child0_child0_child0_child0_child0.layout_width());
    assert_float_eq!(120, root_child0_child0_child0_child0_child0_child0.layout_height());

    assert_float_eq!(120, root_child0_child0_child0_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child0_child0_child0_child1.layout_top());
    assert_float_eq!(72, root_child0_child0_child0_child0_child1.layout_width());
    assert_float_eq!(39, root_child0_child0_child0_child0_child1.layout_height());

    assert_float_eq!(36, root_child0_child0_child0_child0_child1_child0.layout_left());
    assert_float_eq!(21, root_child0_child0_child0_child0_child1_child0.layout_top());
    assert_float_eq!(0, root_child0_child0_child0_child0_child1_child0.layout_width());
    assert_float_eq!(0, root_child0_child0_child0_child0_child1_child0.layout_height());

    assert_float_eq!(36, root_child0_child0_child0_child0_child1_child1.layout_left());
    assert_float_eq!(21, root_child0_child0_child0_child0_child1_child1.layout_top());
    assert_float_eq!(0, root_child0_child0_child0_child0_child1_child1.layout_width());
    assert_float_eq!(0, root_child0_child0_child0_child0_child1_child1.layout_height());

    assert_float_eq!(0, root_child0_child0_child1.layout_left());
    assert_float_eq!(144, root_child0_child0_child1.layout_top());
    assert_float_eq!(1080, root_child0_child0_child1.layout_width());
    assert_float_eq!(96, root_child0_child0_child1.layout_height());

    assert_float_eq!(174, root_child0_child0_child1_child0.layout_left());
    assert_float_eq!(24, root_child0_child0_child1_child0.layout_top());
    assert_float_eq!(906, root_child0_child0_child1_child0.layout_width());
    assert_float_eq!(72, root_child0_child0_child1_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child1_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child1_child0_child0.layout_top());
    assert_float_eq!(72, root_child0_child0_child1_child0_child0.layout_width());
    assert_float_eq!(72, root_child0_child0_child1_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child1_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child1_child0_child0_child0.layout_top());
    assert_float_eq!(72, root_child0_child0_child1_child0_child0_child0.layout_width());
    assert_float_eq!(72, root_child0_child0_child1_child0_child0_child0.layout_height());

    assert_float_eq!(72, root_child0_child0_child1_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child0_child1_child0_child1.layout_top());
    assert_float_eq!(72, root_child0_child0_child1_child0_child1.layout_width());
    assert_float_eq!(39, root_child0_child0_child1_child0_child1.layout_height());

    assert_float_eq!(36, root_child0_child0_child1_child0_child1_child0.layout_left());
    assert_float_eq!(21, root_child0_child0_child1_child0_child1_child0.layout_top());
    assert_float_eq!(0, root_child0_child0_child1_child0_child1_child0.layout_width());
    assert_float_eq!(0, root_child0_child0_child1_child0_child1_child0.layout_height());

    assert_float_eq!(36, root_child0_child0_child1_child0_child1_child1.layout_left());
    assert_float_eq!(21, root_child0_child0_child1_child0_child1_child1.layout_top());
    assert_float_eq!(0, root_child0_child0_child1_child0_child1_child1.layout_width());
    assert_float_eq!(0, root_child0_child0_child1_child0_child1_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(1080, root.layout_width());
    assert_float_eq!(240, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(1080, root_child0.layout_width());
    assert_float_eq!(240, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(1080, root_child0_child0.layout_width());
    assert_float_eq!(240, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(1080, root_child0_child0_child0.layout_width());
    assert_float_eq!(144, root_child0_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0_child0.layout_left());
    assert_float_eq!(24, root_child0_child0_child0_child0.layout_top());
    assert_float_eq!(1044, root_child0_child0_child0_child0.layout_width());
    assert_float_eq!(120, root_child0_child0_child0_child0.layout_height());

    assert_float_eq!(924, root_child0_child0_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0_child0_child0.layout_top());
    assert_float_eq!(120, root_child0_child0_child0_child0_child0.layout_width());
    assert_float_eq!(120, root_child0_child0_child0_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0_child0_child0_child0.layout_top());
    assert_float_eq!(120, root_child0_child0_child0_child0_child0_child0.layout_width());
    assert_float_eq!(120, root_child0_child0_child0_child0_child0_child0.layout_height());

    assert_float_eq!(816, root_child0_child0_child0_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child0_child0_child0_child1.layout_top());
    assert_float_eq!(72, root_child0_child0_child0_child0_child1.layout_width());
    assert_float_eq!(39, root_child0_child0_child0_child0_child1.layout_height());

    assert_float_eq!(36, root_child0_child0_child0_child0_child1_child0.layout_left());
    assert_float_eq!(21, root_child0_child0_child0_child0_child1_child0.layout_top());
    assert_float_eq!(0, root_child0_child0_child0_child0_child1_child0.layout_width());
    assert_float_eq!(0, root_child0_child0_child0_child0_child1_child0.layout_height());

    assert_float_eq!(36, root_child0_child0_child0_child0_child1_child1.layout_left());
    assert_float_eq!(21, root_child0_child0_child0_child0_child1_child1.layout_top());
    assert_float_eq!(0, root_child0_child0_child0_child0_child1_child1.layout_width());
    assert_float_eq!(0, root_child0_child0_child0_child0_child1_child1.layout_height());

    assert_float_eq!(0, root_child0_child0_child1.layout_left());
    assert_float_eq!(144, root_child0_child0_child1.layout_top());
    assert_float_eq!(1080, root_child0_child0_child1.layout_width());
    assert_float_eq!(96, root_child0_child0_child1.layout_height());

    assert_float_eq!(0, root_child0_child0_child1_child0.layout_left());
    assert_float_eq!(24, root_child0_child0_child1_child0.layout_top());
    assert_float_eq!(906, root_child0_child0_child1_child0.layout_width());
    assert_float_eq!(72, root_child0_child0_child1_child0.layout_height());

    assert_float_eq!(834, root_child0_child0_child1_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child1_child0_child0.layout_top());
    assert_float_eq!(72, root_child0_child0_child1_child0_child0.layout_width());
    assert_float_eq!(72, root_child0_child0_child1_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child1_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child1_child0_child0_child0.layout_top());
    assert_float_eq!(72, root_child0_child0_child1_child0_child0_child0.layout_width());
    assert_float_eq!(72, root_child0_child0_child1_child0_child0_child0.layout_height());

    assert_float_eq!(726, root_child0_child0_child1_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child0_child1_child0_child1.layout_top());
    assert_float_eq!(72, root_child0_child0_child1_child0_child1.layout_width());
    assert_float_eq!(39, root_child0_child0_child1_child0_child1.layout_height());

    assert_float_eq!(36, root_child0_child0_child1_child0_child1_child0.layout_left());
    assert_float_eq!(21, root_child0_child0_child1_child0_child1_child0.layout_top());
    assert_float_eq!(0, root_child0_child0_child1_child0_child1_child0.layout_width());
    assert_float_eq!(0, root_child0_child0_child1_child0_child1_child0.layout_height());

    assert_float_eq!(36, root_child0_child0_child1_child0_child1_child1.layout_left());
    assert_float_eq!(21, root_child0_child0_child1_child0_child1_child1.layout_top());
    assert_float_eq!(0, root_child0_child0_child1_child0_child1_child1.layout_width());
    assert_float_eq!(0, root_child0_child0_child1_child0_child1_child1.layout_height());
}
