//! Ported from `tests/YGRelayoutTest.cpp` (upstream).

#[macro_use]
mod common;

use yoga::{Direction, Edge, ExperimentalFeature, NodeRef, PositionType, YG_UNDEFINED};

#[test]
fn dont_cache_computed_flex_basis_between_layouts() {
    let config = yoga::config::new_config();
    config
        .borrow_mut()
        .set_experimental_feature_enabled(ExperimentalFeature::WebFlexBasis, true);

    let root = NodeRef::with_config(config.clone());
    root.set_style_height_percent(100.0);
    root.set_style_width_percent(100.0);

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_style_flex_basis_percent(100.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(100.0, YG_UNDEFINED, Direction::LTR);
    root.calculate_layout(100.0, 100.0, Direction::LTR);

    assert_float_eq!(100.0, root_child0.layout_height());
}

#[test]
fn recalculate_resolved_dimension_onchange() {
    let root = NodeRef::new();

    let root_child0 = NodeRef::new();
    root_child0.set_style_min_height(10.0);
    root_child0.set_style_max_height(10.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert_float_eq!(10.0, root_child0.layout_height());

    root_child0.set_style_min_height(YG_UNDEFINED);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root_child0.layout_height());
}

#[test]
fn relayout_containing_block_size_changes() {
    let config = yoga::config::new_config();

    let root = NodeRef::with_config(config.clone());
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_style_position_type(PositionType::Relative);
    root_child0.set_style_margin(Edge::Left, 4.0);
    root_child0.set_style_margin(Edge::Top, 5.0);
    root_child0.set_style_margin(Edge::Right, 9.0);
    root_child0.set_style_margin(Edge::Bottom, 1.0);
    root_child0.set_style_padding(Edge::Left, 2.0);
    root_child0.set_style_padding(Edge::Top, 9.0);
    root_child0.set_style_padding(Edge::Right, 11.0);
    root_child0.set_style_padding(Edge::Bottom, 13.0);
    root_child0.set_style_border(Edge::Left, 5.0);
    root_child0.set_style_border(Edge::Top, 6.0);
    root_child0.set_style_border(Edge::Right, 7.0);
    root_child0.set_style_border(Edge::Bottom, 8.0);
    root_child0.set_style_width(500.0);
    root_child0.set_style_height(500.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = NodeRef::with_config(config.clone());
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_margin(Edge::Left, 8.0);
    root_child0_child0.set_style_margin(Edge::Top, 6.0);
    root_child0_child0.set_style_margin(Edge::Right, 3.0);
    root_child0_child0.set_style_margin(Edge::Bottom, 9.0);
    root_child0_child0.set_style_padding(Edge::Left, 1.0);
    root_child0_child0.set_style_padding(Edge::Top, 7.0);
    root_child0_child0.set_style_padding(Edge::Right, 9.0);
    root_child0_child0.set_style_padding(Edge::Bottom, 4.0);
    root_child0_child0.set_style_border(Edge::Left, 8.0);
    root_child0_child0.set_style_border(Edge::Top, 10.0);
    root_child0_child0.set_style_border(Edge::Right, 2.0);
    root_child0_child0.set_style_border(Edge::Bottom, 1.0);
    root_child0_child0.set_style_width(200.0);
    root_child0_child0.set_style_height(200.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = NodeRef::with_config(config.clone());
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_position(Edge::Left, 2.0);
    root_child0_child0_child0.set_style_position(Edge::Right, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Left, 9.0);
    root_child0_child0_child0.set_style_margin(Edge::Top, 12.0);
    root_child0_child0_child0.set_style_margin(Edge::Right, 4.0);
    root_child0_child0_child0.set_style_margin(Edge::Bottom, 7.0);
    root_child0_child0_child0.set_style_padding(Edge::Left, 5.0);
    root_child0_child0_child0.set_style_padding(Edge::Top, 3.0);
    root_child0_child0_child0.set_style_padding(Edge::Right, 8.0);
    root_child0_child0_child0.set_style_padding(Edge::Bottom, 10.0);
    root_child0_child0_child0.set_style_border(Edge::Left, 2.0);
    root_child0_child0_child0.set_style_border(Edge::Top, 1.0);
    root_child0_child0_child0.set_style_border(Edge::Right, 5.0);
    root_child0_child0_child0.set_style_border(Edge::Bottom, 9.0);
    root_child0_child0_child0.set_style_width_percent(41.0);
    root_child0_child0_child0.set_style_height_percent(63.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(513.0, root.layout_width());
    assert_float_eq!(506.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(500.0, root_child0.layout_width());
    assert_float_eq!(500.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0.layout_height());

    assert_float_eq!(1.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(306.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(513.0, root.layout_width());
    assert_float_eq!(506.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(500.0, root_child0.layout_width());
    assert_float_eq!(500.0, root_child0.layout_height());

    assert_float_eq!(279.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0.layout_height());

    assert_float_eq!(-2.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(306.0, root_child0_child0_child0.layout_height());

    // Relayout starts here
    root_child0.set_style_width(456.0);
    root_child0.set_style_height(432.0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(469.0, root.layout_width());
    assert_float_eq!(438.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(456.0, root_child0.layout_width());
    assert_float_eq!(432.0, root_child0.layout_height());

    assert_float_eq!(15.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0.layout_height());

    assert_float_eq!(1.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(182.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(263.0, root_child0_child0_child0.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(469.0, root.layout_width());
    assert_float_eq!(438.0, root.layout_height());

    assert_float_eq!(4.0, root_child0.layout_left());
    assert_float_eq!(5.0, root_child0.layout_top());
    assert_float_eq!(456.0, root_child0.layout_width());
    assert_float_eq!(432.0, root_child0.layout_height());

    assert_float_eq!(235.0, root_child0_child0.layout_left());
    assert_float_eq!(21.0, root_child0_child0.layout_top());
    assert_float_eq!(200.0, root_child0_child0.layout_width());
    assert_float_eq!(200.0, root_child0_child0.layout_height());

    assert_float_eq!(16.0, root_child0_child0_child0.layout_left());
    assert_float_eq!(29.0, root_child0_child0_child0.layout_top());
    assert_float_eq!(182.0, root_child0_child0_child0.layout_width());
    assert_float_eq!(263.0, root_child0_child0_child0.layout_height());
}

#[test]
fn has_new_layout_flag_set_static() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_position_type(PositionType::Static);
    root_child0.set_style_width(10.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child1 = NodeRef::new();
    root_child0_child1.set_style_position_type(PositionType::Absolute);
    root_child0_child1.set_style_width(5.0);
    root_child0_child1.set_style_height(5.0);
    root_child0.insert_child(&root_child0_child1, 0);

    let root_child0_child0 = NodeRef::new();
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_width(5.0);
    root_child0_child0.set_style_height(5.0);
    root_child0.insert_child(&root_child0_child0, 1);

    let root_child0_child0_child0 = NodeRef::new();
    root_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0.set_style_width_percent(1.0);
    root_child0_child0_child0.set_style_height(1.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    root.set_has_new_layout(false);
    root_child0.set_has_new_layout(false);
    root_child0_child0.set_has_new_layout(false);
    root_child0_child0_child0.set_has_new_layout(false);

    root.set_style_width(110.0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert!(root.has_new_layout());
    assert!(root_child0.has_new_layout());
    assert!(root_child0_child0.has_new_layout());
    assert!(root_child0_child0_child0.has_new_layout());
}
