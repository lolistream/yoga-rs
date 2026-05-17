//! Ported from `tests/YGAlignBaselineTest.cpp` (upstream).

#[macro_use]
mod common;

use yoga::{
    Align, ConfigRef, Direction, FlexDirection, MeasureMode, NodeRef, Size, YG_UNDEFINED,
};

fn config_new() -> ConfigRef {
    yoga::config::new_config()
}
fn node_new(cfg: &ConfigRef) -> NodeRef {
    NodeRef::with_config(cfg.clone())
}

fn baseline_func(_n: &NodeRef, _w: f32, h: f32) -> f32 {
    h / 2.0
}

fn measure1(
    _n: &NodeRef,
    _w: f32,
    _wm: MeasureMode,
    _h: f32,
    _hm: MeasureMode,
) -> Size {
    Size { width: 42.0, height: 50.0 }
}

fn measure2(
    _n: &NodeRef,
    _w: f32,
    _wm: MeasureMode,
    _h: f32,
    _hm: MeasureMode,
) -> Size {
    Size { width: 279.0, height: 126.0 }
}

fn create_node(
    config: &ConfigRef,
    direction: FlexDirection,
    width: i32,
    height: i32,
    align_baseline: bool,
) -> NodeRef {
    let node = node_new(config);
    node.set_style_flex_direction(direction);
    if align_baseline {
        node.set_style_align_items(Align::Baseline);
    }
    node.set_style_width(width as f32);
    node.set_style_height(height as f32);
    node
}

// Test case for bug in T32999822
#[test]
fn align_baseline_parent_ht_not_specified() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_content(Align::Stretch);
    root.set_style_align_items(Align::Baseline);
    root.set_style_width(340.0);
    root.set_style_max_height(170.0);
    root.set_style_min_height(0.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(0.0);
    root_child0.set_style_flex_shrink(1.0);
    root_child0.set_measure_fn(measure1);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(0.0);
    root_child1.set_style_flex_shrink(1.0);
    root_child1.set_measure_fn(measure2);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(340.0, root.layout_width());
    assert_float_eq!(126.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(42.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());
    assert_float_eq!(76.0, root_child0.layout_top());

    assert_float_eq!(42.0, root_child1.layout_left());
    assert_float_eq!(0.0, root_child1.layout_top());
    assert_float_eq!(279.0, root_child1.layout_width());
    assert_float_eq!(126.0, root_child1.layout_height());
}

#[test]
fn align_baseline_with_no_parent_ht() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);
    root.set_style_width(150.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(40.0);
    root_child1.set_baseline_fn(baseline_func);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(150.0, root.layout_width());
    assert_float_eq!(70.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    assert_float_eq!(50.0, root_child1.layout_left());
    assert_float_eq!(30.0, root_child1.layout_top());
    assert_float_eq!(50.0, root_child1.layout_width());
    assert_float_eq!(40.0, root_child1.layout_height());
}

#[test]
fn align_baseline_with_no_baseline_func_and_no_parent_ht() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);
    root.set_style_width(150.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(80.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(50.0);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(150.0, root.layout_width());
    assert_float_eq!(80.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(80.0, root_child0.layout_height());

    assert_float_eq!(50.0, root_child1.layout_left());
    assert_float_eq!(30.0, root_child1.layout_top());
    assert_float_eq!(50.0, root_child1.layout_width());
    assert_float_eq!(50.0, root_child1.layout_height());
}

#[test]
fn align_baseline_parent_using_child_in_column_as_reference() {
    let config = config_new();

    let root = create_node(&config, FlexDirection::Row, 1000, 1000, true);

    let root_child0 = create_node(&config, FlexDirection::Column, 500, 600, false);
    root.insert_child(&root_child0, 0);

    let root_child1 = create_node(&config, FlexDirection::Column, 500, 800, false);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = create_node(&config, FlexDirection::Column, 500, 300, false);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = create_node(&config, FlexDirection::Column, 500, 400, false);
    root_child1_child1.set_baseline_fn(baseline_func);
    root_child1_child1.set_is_reference_baseline(true);
    root_child1.insert_child(&root_child1_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());

    assert_float_eq!(500.0, root_child1.layout_left());
    assert_float_eq!(100.0, root_child1.layout_top());

    assert_float_eq!(0.0, root_child1_child0.layout_left());
    assert_float_eq!(0.0, root_child1_child0.layout_top());

    assert_float_eq!(0.0, root_child1_child1.layout_left());
    assert_float_eq!(300.0, root_child1_child1.layout_top());
}

#[test]
fn align_baseline_parent_using_child_with_padding_in_column_as_reference() {
    let config = config_new();

    let root = create_node(&config, FlexDirection::Row, 1000, 1000, true);

    let root_child0 = create_node(&config, FlexDirection::Column, 500, 600, false);
    root.insert_child(&root_child0, 0);

    let root_child1 = create_node(&config, FlexDirection::Column, 500, 800, false);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = create_node(&config, FlexDirection::Column, 500, 300, false);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = create_node(&config, FlexDirection::Column, 500, 400, false);
    root_child1_child1.set_baseline_fn(baseline_func);
    root_child1_child1.set_is_reference_baseline(true);
    root_child1_child1.set_style_padding(yoga::Edge::Left, 100.0);
    root_child1_child1.set_style_padding(yoga::Edge::Right, 100.0);
    root_child1_child1.set_style_padding(yoga::Edge::Top, 100.0);
    root_child1_child1.set_style_padding(yoga::Edge::Bottom, 100.0);
    root_child1.insert_child(&root_child1_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());

    assert_float_eq!(500.0, root_child1.layout_left());
    assert_float_eq!(100.0, root_child1.layout_top());

    assert_float_eq!(0.0, root_child1_child0.layout_left());
    assert_float_eq!(0.0, root_child1_child0.layout_top());

    assert_float_eq!(0.0, root_child1_child1.layout_left());
    assert_float_eq!(300.0, root_child1_child1.layout_top());
}

#[test]
fn align_baseline_parent_with_padding_using_child_in_column_as_reference() {
    let config = config_new();

    let root = create_node(&config, FlexDirection::Row, 1000, 1000, true);

    let root_child0 = create_node(&config, FlexDirection::Column, 500, 600, false);
    root.insert_child(&root_child0, 0);

    let root_child1 = create_node(&config, FlexDirection::Column, 500, 800, false);
    root_child1.set_style_padding(yoga::Edge::Left, 100.0);
    root_child1.set_style_padding(yoga::Edge::Right, 100.0);
    root_child1.set_style_padding(yoga::Edge::Top, 100.0);
    root_child1.set_style_padding(yoga::Edge::Bottom, 100.0);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = create_node(&config, FlexDirection::Column, 500, 300, false);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = create_node(&config, FlexDirection::Column, 500, 400, false);
    root_child1_child1.set_baseline_fn(baseline_func);
    root_child1_child1.set_is_reference_baseline(true);
    root_child1.insert_child(&root_child1_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());

    assert_float_eq!(500.0, root_child1.layout_left());
    assert_float_eq!(0.0, root_child1.layout_top());

    assert_float_eq!(100.0, root_child1_child0.layout_left());
    assert_float_eq!(100.0, root_child1_child0.layout_top());

    assert_float_eq!(100.0, root_child1_child1.layout_left());
    assert_float_eq!(400.0, root_child1_child1.layout_top());
}

#[test]
fn align_baseline_parent_with_margin_using_child_in_column_as_reference() {
    let config = config_new();

    let root = create_node(&config, FlexDirection::Row, 1000, 1000, true);

    let root_child0 = create_node(&config, FlexDirection::Column, 500, 600, false);
    root.insert_child(&root_child0, 0);

    let root_child1 = create_node(&config, FlexDirection::Column, 500, 800, false);
    root_child1.set_style_margin(yoga::Edge::Left, 100.0);
    root_child1.set_style_margin(yoga::Edge::Right, 100.0);
    root_child1.set_style_margin(yoga::Edge::Top, 100.0);
    root_child1.set_style_margin(yoga::Edge::Bottom, 100.0);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = create_node(&config, FlexDirection::Column, 500, 300, false);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = create_node(&config, FlexDirection::Column, 500, 400, false);
    root_child1_child1.set_baseline_fn(baseline_func);
    root_child1_child1.set_is_reference_baseline(true);
    root_child1.insert_child(&root_child1_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());

    assert_float_eq!(600.0, root_child1.layout_left());
    assert_float_eq!(100.0, root_child1.layout_top());

    assert_float_eq!(0.0, root_child1_child0.layout_left());
    assert_float_eq!(0.0, root_child1_child0.layout_top());

    assert_float_eq!(0.0, root_child1_child1.layout_left());
    assert_float_eq!(300.0, root_child1_child1.layout_top());
}

#[test]
fn align_baseline_parent_using_child_with_margin_in_column_as_reference() {
    let config = config_new();

    let root = create_node(&config, FlexDirection::Row, 1000, 1000, true);

    let root_child0 = create_node(&config, FlexDirection::Column, 500, 600, false);
    root.insert_child(&root_child0, 0);

    let root_child1 = create_node(&config, FlexDirection::Column, 500, 800, false);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = create_node(&config, FlexDirection::Column, 500, 300, false);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = create_node(&config, FlexDirection::Column, 500, 400, false);
    root_child1_child1.set_baseline_fn(baseline_func);
    root_child1_child1.set_is_reference_baseline(true);
    root_child1_child1.set_style_margin(yoga::Edge::Left, 100.0);
    root_child1_child1.set_style_margin(yoga::Edge::Right, 100.0);
    root_child1_child1.set_style_margin(yoga::Edge::Top, 100.0);
    root_child1_child1.set_style_margin(yoga::Edge::Bottom, 100.0);
    root_child1.insert_child(&root_child1_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());

    assert_float_eq!(500.0, root_child1.layout_left());
    assert_float_eq!(0.0, root_child1.layout_top());

    assert_float_eq!(0.0, root_child1_child0.layout_left());
    assert_float_eq!(0.0, root_child1_child0.layout_top());

    assert_float_eq!(100.0, root_child1_child1.layout_left());
    assert_float_eq!(400.0, root_child1_child1.layout_top());
}

#[test]
fn align_baseline_parent_using_child_in_row_as_reference() {
    let config = config_new();

    let root = create_node(&config, FlexDirection::Row, 1000, 1000, true);

    let root_child0 = create_node(&config, FlexDirection::Column, 500, 600, false);
    root.insert_child(&root_child0, 0);

    let root_child1 = create_node(&config, FlexDirection::Row, 500, 800, true);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = create_node(&config, FlexDirection::Column, 500, 500, false);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = create_node(&config, FlexDirection::Column, 500, 400, false);
    root_child1_child1.set_baseline_fn(baseline_func);
    root_child1_child1.set_is_reference_baseline(true);
    root_child1.insert_child(&root_child1_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());

    assert_float_eq!(500.0, root_child1.layout_left());
    assert_float_eq!(100.0, root_child1.layout_top());

    assert_float_eq!(0.0, root_child1_child0.layout_left());
    assert_float_eq!(0.0, root_child1_child0.layout_top());

    assert_float_eq!(500.0, root_child1_child1.layout_left());
    assert_float_eq!(300.0, root_child1_child1.layout_top());
}

#[test]
fn align_baseline_parent_using_child_with_padding_in_row_as_reference() {
    let config = config_new();

    let root = create_node(&config, FlexDirection::Row, 1000, 1000, true);

    let root_child0 = create_node(&config, FlexDirection::Column, 500, 600, false);
    root.insert_child(&root_child0, 0);

    let root_child1 = create_node(&config, FlexDirection::Row, 500, 800, true);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = create_node(&config, FlexDirection::Column, 500, 500, false);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = create_node(&config, FlexDirection::Column, 500, 400, false);
    root_child1_child1.set_baseline_fn(baseline_func);
    root_child1_child1.set_is_reference_baseline(true);
    root_child1_child1.set_style_padding(yoga::Edge::Left, 100.0);
    root_child1_child1.set_style_padding(yoga::Edge::Right, 100.0);
    root_child1_child1.set_style_padding(yoga::Edge::Top, 100.0);
    root_child1_child1.set_style_padding(yoga::Edge::Bottom, 100.0);
    root_child1.insert_child(&root_child1_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());

    assert_float_eq!(500.0, root_child1.layout_left());
    assert_float_eq!(100.0, root_child1.layout_top());

    assert_float_eq!(0.0, root_child1_child0.layout_left());
    assert_float_eq!(0.0, root_child1_child0.layout_top());

    assert_float_eq!(500.0, root_child1_child1.layout_left());
    assert_float_eq!(300.0, root_child1_child1.layout_top());
}

#[test]
fn align_baseline_parent_using_child_with_margin_in_row_as_reference() {
    let config = config_new();

    let root = create_node(&config, FlexDirection::Row, 1000, 1000, true);

    let root_child0 = create_node(&config, FlexDirection::Column, 500, 600, false);
    root.insert_child(&root_child0, 0);

    let root_child1 = create_node(&config, FlexDirection::Row, 500, 800, true);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = create_node(&config, FlexDirection::Column, 500, 500, false);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = create_node(&config, FlexDirection::Column, 500, 400, false);
    root_child1_child1.set_baseline_fn(baseline_func);
    root_child1_child1.set_is_reference_baseline(true);
    root_child1_child1.set_style_margin(yoga::Edge::Left, 100.0);
    root_child1_child1.set_style_margin(yoga::Edge::Right, 100.0);
    root_child1_child1.set_style_margin(yoga::Edge::Top, 100.0);
    root_child1_child1.set_style_margin(yoga::Edge::Bottom, 100.0);
    root_child1.insert_child(&root_child1_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());

    assert_float_eq!(500.0, root_child1.layout_left());
    assert_float_eq!(100.0, root_child1.layout_top());

    assert_float_eq!(0.0, root_child1_child0.layout_left());
    assert_float_eq!(0.0, root_child1_child0.layout_top());

    assert_float_eq!(600.0, root_child1_child1.layout_left());
    assert_float_eq!(300.0, root_child1_child1.layout_top());
}

#[test]
fn align_baseline_parent_using_child_in_column_as_reference_with_no_baseline_func() {
    let config = config_new();

    let root = create_node(&config, FlexDirection::Row, 1000, 1000, true);

    let root_child0 = create_node(&config, FlexDirection::Column, 500, 600, false);
    root.insert_child(&root_child0, 0);

    let root_child1 = create_node(&config, FlexDirection::Column, 500, 800, false);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = create_node(&config, FlexDirection::Column, 500, 300, false);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = create_node(&config, FlexDirection::Column, 500, 400, false);
    root_child1_child1.set_is_reference_baseline(true);
    root_child1.insert_child(&root_child1_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(100.0, root_child0.layout_top());

    assert_float_eq!(500.0, root_child1.layout_left());
    assert_float_eq!(0.0, root_child1.layout_top());

    assert_float_eq!(0.0, root_child1_child0.layout_left());
    assert_float_eq!(0.0, root_child1_child0.layout_top());

    assert_float_eq!(0.0, root_child1_child1.layout_left());
    assert_float_eq!(300.0, root_child1_child1.layout_top());
}

#[test]
fn align_baseline_parent_using_child_in_row_as_reference_with_no_baseline_func() {
    let config = config_new();

    let root = create_node(&config, FlexDirection::Row, 1000, 1000, true);

    let root_child0 = create_node(&config, FlexDirection::Column, 500, 600, false);
    root.insert_child(&root_child0, 0);

    let root_child1 = create_node(&config, FlexDirection::Row, 500, 800, true);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = create_node(&config, FlexDirection::Column, 500, 500, false);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = create_node(&config, FlexDirection::Column, 500, 400, false);
    root_child1_child1.set_is_reference_baseline(true);
    root_child1.insert_child(&root_child1_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());

    assert_float_eq!(500.0, root_child1.layout_left());
    assert_float_eq!(100.0, root_child1.layout_top());

    assert_float_eq!(0.0, root_child1_child0.layout_left());
    assert_float_eq!(0.0, root_child1_child0.layout_top());

    assert_float_eq!(500.0, root_child1_child1.layout_left());
    assert_float_eq!(100.0, root_child1_child1.layout_top());
}

#[test]
fn align_baseline_parent_using_child_in_column_as_reference_with_height_not_specified() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);
    root.set_style_width(1000.0);

    let root_child0 = create_node(&config, FlexDirection::Column, 500, 600, false);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_direction(FlexDirection::Column);
    root_child1.set_style_width(500.0);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = create_node(&config, FlexDirection::Column, 500, 300, false);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = create_node(&config, FlexDirection::Column, 500, 400, false);
    root_child1_child1.set_baseline_fn(baseline_func);
    root_child1_child1.set_is_reference_baseline(true);
    root_child1.insert_child(&root_child1_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(800.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());

    assert_float_eq!(500.0, root_child1.layout_left());
    assert_float_eq!(100.0, root_child1.layout_top());
    assert_float_eq!(700.0, root_child1.layout_height());

    assert_float_eq!(0.0, root_child1_child0.layout_left());
    assert_float_eq!(0.0, root_child1_child0.layout_top());

    assert_float_eq!(0.0, root_child1_child1.layout_left());
    assert_float_eq!(300.0, root_child1_child1.layout_top());
}

#[test]
fn align_baseline_parent_using_child_in_row_as_reference_with_height_not_specified() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);
    root.set_style_width(1000.0);

    let root_child0 = create_node(&config, FlexDirection::Column, 500, 600, false);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_direction(FlexDirection::Row);
    root_child1.set_style_width(500.0);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = create_node(&config, FlexDirection::Column, 500, 500, false);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = create_node(&config, FlexDirection::Column, 500, 400, false);
    root_child1_child1.set_baseline_fn(baseline_func);
    root_child1_child1.set_is_reference_baseline(true);
    root_child1.insert_child(&root_child1_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(900.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());

    assert_float_eq!(500.0, root_child1.layout_left());
    assert_float_eq!(400.0, root_child1.layout_top());
    assert_float_eq!(500.0, root_child1.layout_height());

    assert_float_eq!(0.0, root_child1_child0.layout_left());
    assert_float_eq!(0.0, root_child1_child0.layout_top());

    assert_float_eq!(500.0, root_child1_child1.layout_left());
    assert_float_eq!(0.0, root_child1_child1.layout_top());
}

#[test]
fn align_baseline_parent_using_child_in_column_as_reference_with_no_baseline_func_and_height_not_specified() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);
    root.set_style_width(1000.0);

    let root_child0 = create_node(&config, FlexDirection::Column, 500, 600, false);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_direction(FlexDirection::Column);
    root_child1.set_style_width(500.0);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = create_node(&config, FlexDirection::Column, 500, 300, false);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = create_node(&config, FlexDirection::Column, 500, 400, false);
    root_child1_child1.set_is_reference_baseline(true);
    root_child1.insert_child(&root_child1_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(700.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(100.0, root_child0.layout_top());

    assert_float_eq!(500.0, root_child1.layout_left());
    assert_float_eq!(0.0, root_child1.layout_top());
    assert_float_eq!(700.0, root_child1.layout_height());

    assert_float_eq!(0.0, root_child1_child0.layout_left());
    assert_float_eq!(0.0, root_child1_child0.layout_top());

    assert_float_eq!(0.0, root_child1_child1.layout_left());
    assert_float_eq!(300.0, root_child1_child1.layout_top());
}

#[test]
fn align_baseline_parent_using_child_in_row_as_reference_with_no_baseline_func_and_height_not_specified() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);
    root.set_style_width(1000.0);

    let root_child0 = create_node(&config, FlexDirection::Column, 500, 600, false);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_direction(FlexDirection::Row);
    root_child1.set_style_width(500.0);
    root.insert_child(&root_child1, 1);

    let root_child1_child0 = create_node(&config, FlexDirection::Column, 500, 500, false);
    root_child1.insert_child(&root_child1_child0, 0);

    let root_child1_child1 = create_node(&config, FlexDirection::Column, 500, 400, false);
    root_child1_child1.set_is_reference_baseline(true);
    root_child1.insert_child(&root_child1_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(700.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());

    assert_float_eq!(500.0, root_child1.layout_left());
    assert_float_eq!(200.0, root_child1.layout_top());
    assert_float_eq!(500.0, root_child1.layout_height());

    assert_float_eq!(0.0, root_child1_child0.layout_left());
    assert_float_eq!(0.0, root_child1_child0.layout_top());

    assert_float_eq!(500.0, root_child1_child1.layout_left());
    assert_float_eq!(0.0, root_child1_child1.layout_top());
}
