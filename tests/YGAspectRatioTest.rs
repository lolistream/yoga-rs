//! Ported from `tests/generated/YGAspectRatioTest.cpp` (upstream, generated).

#[macro_use]
mod common;

use yoga::{ConfigRef, Direction, FlexDirection, NodeRef, Overflow, PositionType, YG_UNDEFINED};

fn config_new() -> ConfigRef { yoga::config::new_config() }
fn node_new(cfg: &ConfigRef) -> NodeRef { NodeRef::with_config(cfg.clone()) }


#[test]
fn aspect_ratio_does_not_stretch_cross_axis_dim() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(300.0);
    root.set_style_height(300.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_shrink(1.0);
    root_child0.set_style_flex_basis_percent(0.0);
    root_child0.set_style_overflow(Overflow::Scroll);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = node_new(&config);
    root_child0_child0_child0.set_style_flex_grow(2.0);
    root_child0_child0_child0.set_style_flex_shrink(1.0);
    root_child0_child0_child0.set_style_flex_basis_percent(0.0);
    root_child0_child0_child0.set_style_aspect_ratio(1.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child0_child1 = node_new(&config);
    root_child0_child0_child1.set_style_width(5.0);
    root_child0_child0.insert_child(&root_child0_child0_child1, 1);

    let root_child0_child0_child2 = node_new(&config);
    root_child0_child0_child2.set_style_flex_grow(1.0);
    root_child0_child0_child2.set_style_flex_shrink(1.0);
    root_child0_child0_child2.set_style_flex_basis_percent(0.0);
    root_child0_child0.insert_child(&root_child0_child0_child2, 2);

    let root_child0_child0_child2_child0 = node_new(&config);
    root_child0_child0_child2_child0.set_style_flex_grow(1.0);
    root_child0_child0_child2_child0.set_style_flex_shrink(1.0);
    root_child0_child0_child2_child0.set_style_flex_basis_percent(0.0);
    root_child0_child0_child2_child0.set_style_aspect_ratio(1.0);
    root_child0_child0_child2.insert_child(&root_child0_child0_child2_child0, 0);

    let root_child0_child0_child2_child0_child0 = node_new(&config);
    root_child0_child0_child2_child0_child0.set_style_width(5.0);
    root_child0_child0_child2_child0.insert_child(&root_child0_child0_child2_child0_child0, 0);

    let root_child0_child0_child2_child0_child1 = node_new(&config);
    root_child0_child0_child2_child0_child1.set_style_flex_grow(1.0);
    root_child0_child0_child2_child0_child1.set_style_flex_shrink(1.0);
    root_child0_child0_child2_child0_child1.set_style_flex_basis_percent(0.0);
    root_child0_child0_child2_child0_child1.set_style_aspect_ratio(1.0);
    root_child0_child0_child2_child0.insert_child(&root_child0_child0_child2_child0_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(300, root_child0.layout_width());
    assert_float_eq!(300, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(300, root_child0_child0.layout_width());
    assert_float_eq!(197, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(197, root_child0_child0_child0.layout_width());
    assert_float_eq!(197, root_child0_child0_child0.layout_height());

    assert_float_eq!(197, root_child0_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child0_child1.layout_top());
    assert_float_eq!(5, root_child0_child0_child1.layout_width());
    assert_float_eq!(197, root_child0_child0_child1.layout_height());

    assert_float_eq!(202, root_child0_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child0_child2.layout_top());
    assert_float_eq!(98, root_child0_child0_child2.layout_width());
    assert_float_eq!(197, root_child0_child0_child2.layout_height());

    assert_float_eq!(0, root_child0_child0_child2_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child2_child0.layout_top());
    assert_float_eq!(98, root_child0_child0_child2_child0.layout_width());
    assert_float_eq!(197, root_child0_child0_child2_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child2_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child2_child0_child0.layout_top());
    assert_float_eq!(5, root_child0_child0_child2_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0_child2_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child2_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child0_child2_child0_child1.layout_top());
    assert_float_eq!(98, root_child0_child0_child2_child0_child1.layout_width());
    assert_float_eq!(197, root_child0_child0_child2_child0_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(300, root.layout_width());
    assert_float_eq!(300, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(300, root_child0.layout_width());
    assert_float_eq!(300, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(300, root_child0_child0.layout_width());
    assert_float_eq!(197, root_child0_child0.layout_height());

    assert_float_eq!(103, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(197, root_child0_child0_child0.layout_width());
    assert_float_eq!(197, root_child0_child0_child0.layout_height());

    assert_float_eq!(98, root_child0_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child0_child1.layout_top());
    assert_float_eq!(5, root_child0_child0_child1.layout_width());
    assert_float_eq!(197, root_child0_child0_child1.layout_height());

    assert_float_eq!(0, root_child0_child0_child2.layout_left());
    assert_float_eq!(0, root_child0_child0_child2.layout_top());
    assert_float_eq!(98, root_child0_child0_child2.layout_width());
    assert_float_eq!(197, root_child0_child0_child2.layout_height());

    assert_float_eq!(0, root_child0_child0_child2_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child2_child0.layout_top());
    assert_float_eq!(98, root_child0_child0_child2_child0.layout_width());
    assert_float_eq!(197, root_child0_child0_child2_child0.layout_height());

    assert_float_eq!(93, root_child0_child0_child2_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child2_child0_child0.layout_top());
    assert_float_eq!(5, root_child0_child0_child2_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0_child2_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child2_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child0_child2_child0_child1.layout_top());
    assert_float_eq!(98, root_child0_child0_child2_child0_child1.layout_width());
    assert_float_eq!(197, root_child0_child0_child2_child0_child1.layout_height());
}

#[test]
fn zero_aspect_ratio_behaves_like_auto() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(300.0);
    root.set_style_height(300.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_aspect_ratio(0.0);
    root_child0.set_style_width(50.0);
    root.insert_child(&root_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(300.0, root.layout_width());
    assert_float_eq!(300.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(0.0, root_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(300.0, root.layout_width());
    assert_float_eq!(300.0, root.layout_height());

    assert_float_eq!(250.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(0.0, root_child0.layout_height());
}
