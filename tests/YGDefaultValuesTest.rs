//! Ported from `tests/YGDefaultValuesTest.cpp`.

#[macro_use]
mod common;

use yoga::{
    float_is_undefined, Align, BoxSizing, ConfigRef, Direction, Edge, FlexDirection,
    Justify, NodeRef, Overflow, PositionType, Unit, Wrap, YG_UNDEFINED,
};

fn config_new() -> ConfigRef { yoga::config::new_config() }

#[test]
fn assert_default_values() {
    let root = NodeRef::new();

    assert_eq!(0_usize, root.child_count());

    assert_eq!(Direction::Inherit, root.style_direction());
    assert_eq!(FlexDirection::Column, root.style_flex_direction());
    assert_eq!(Justify::FlexStart, root.style_justify_content());
    assert_eq!(Align::FlexStart, root.style_align_content());
    assert_eq!(Align::Stretch, root.style_align_items());
    assert_eq!(Align::Auto, root.style_align_self());
    assert_eq!(PositionType::Relative, root.style_position_type());
    assert_eq!(Wrap::NoWrap, root.style_flex_wrap());
    assert_eq!(Overflow::Visible, root.style_overflow());
    assert_float_eq!(0, root.style_flex_grow());
    assert_float_eq!(0, root.style_flex_shrink());
    assert_eq!(Unit::Auto, root.style_flex_basis().unit);

    for edge in [Edge::Left, Edge::Top, Edge::Right, Edge::Bottom, Edge::Start, Edge::End] {
        assert_eq!(Unit::Undefined, root.style_position(edge).unit);
        assert_eq!(Unit::Undefined, root.style_margin(edge).unit);
        assert_eq!(Unit::Undefined, root.style_padding(edge).unit);
        assert!(float_is_undefined(root.style_border(edge)));
    }

    assert_eq!(Unit::Auto, root.style_width().unit);
    assert_eq!(Unit::Auto, root.style_height().unit);
    assert_eq!(Unit::Undefined, root.style_min_width().unit);
    assert_eq!(Unit::Undefined, root.style_min_height().unit);
    assert_eq!(Unit::Undefined, root.style_max_width().unit);
    assert_eq!(Unit::Undefined, root.style_max_height().unit);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(0, root.layout_right());
    assert_float_eq!(0, root.layout_bottom());

    for edge in [Edge::Left, Edge::Top, Edge::Right, Edge::Bottom] {
        assert_float_eq!(0, root.layout_margin(edge));
        assert_float_eq!(0, root.layout_padding(edge));
        assert_float_eq!(0, root.layout_border(edge));
    }

    assert!(float_is_undefined(root.layout_width()));
    assert!(float_is_undefined(root.layout_height()));
    assert_eq!(Direction::Inherit, root.layout_direction());
}

#[test]
fn assert_webdefault_values() {
    let config = config_new();
    config.borrow_mut().set_use_web_defaults(true);
    let root = NodeRef::with_config(config);

    assert_eq!(FlexDirection::Row, root.style_flex_direction());
    assert_eq!(Align::Stretch, root.style_align_content());
    assert_float_eq!(1.0, root.style_flex_shrink());
}

#[test]
fn assert_webdefault_values_reset() {
    let config = config_new();
    config.borrow_mut().set_use_web_defaults(true);
    let root = NodeRef::with_config(config);
    root.reset();

    assert_eq!(FlexDirection::Row, root.style_flex_direction());
    assert_eq!(Align::Stretch, root.style_align_content());
    assert_float_eq!(1.0, root.style_flex_shrink());
}

#[test]
fn assert_box_sizing_border_box() {
    let config = config_new();
    let root = NodeRef::with_config(config);
    assert_eq!(BoxSizing::BorderBox, root.style_box_sizing());
    let _ = YG_UNDEFINED;
}

#[test]
fn assert_legacy_stretch_behaviour() {
    // Mirrors `tests/YGDefaultValuesTest.cpp::assert_legacy_stretch_behaviour`.
    let config = config_new();
    config.borrow_mut().set_errata(yoga::Errata::STRETCH_FLEX_BASIS);
    let root = NodeRef::with_config(config.clone());
    root.set_style_width(500.0);
    root.set_style_height(500.0);

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_style_align_items(Align::FlexStart);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = NodeRef::with_config(config.clone());
    root_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0.set_style_flex_shrink(1.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = NodeRef::with_config(config.clone());
    root_child0_child0_child0.set_style_flex_grow(1.0);
    root_child0_child0_child0.set_style_flex_shrink(1.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(500, root_child0.layout_width());
    assert_float_eq!(500, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0.layout_width());
    assert_float_eq!(500, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0_child0.layout_width());
    assert_float_eq!(500, root_child0_child0_child0.layout_height());
}
