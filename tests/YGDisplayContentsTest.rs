//! Ported from `tests/generated/YGDisplayContentsTest.cpp` (upstream, generated).

#[macro_use]
mod common;

use yoga::{ConfigRef, Direction, Display, FlexDirection, NodeRef, PositionType, YG_UNDEFINED};

fn config_new() -> ConfigRef { yoga::config::new_config() }
fn node_new(cfg: &ConfigRef) -> NodeRef { NodeRef::with_config(cfg.clone()) }

#[test]
fn test1() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_position_type(PositionType::Absolute);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_display(Display::Contents);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = node_new(&config);
    root_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0.set_style_flex_shrink(1.0);
    root_child0_child0.set_style_flex_basis_percent(0.0);
    root_child0_child0.set_style_height(10.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child1 = node_new(&config);
    root_child0_child1.set_style_flex_grow(1.0);
    root_child0_child1.set_style_flex_shrink(1.0);
    root_child0_child1.set_style_flex_basis_percent(0.0);
    root_child0_child1.set_style_height(20.0);
    root_child0.insert_child(&root_child0_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(50, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(50, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(100, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(0, root_child0.layout_width());
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(50, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(50, root_child0_child0.layout_width());
    assert_float_eq!(10, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child1.layout_left());
    assert_float_eq!(0, root_child0_child1.layout_top());
    assert_float_eq!(50, root_child0_child1.layout_width());
    assert_float_eq!(20, root_child0_child1.layout_height());
}
