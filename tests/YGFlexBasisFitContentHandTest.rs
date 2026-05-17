//! Ported from `tests/YGFlexBasisFitContentTest.cpp` (upstream).

#[macro_use]
mod common;

use std::cell::Cell;
use std::rc::Rc;
use yoga::{
    ConfigRef, Direction, ExperimentalFeature, FlexDirection, MeasureMode, NodeRef, Overflow,
    Size, YG_UNDEFINED,
};

fn config_new() -> ConfigRef {
    yoga::config::new_config()
}
fn node_new(cfg: &ConfigRef) -> NodeRef {
    NodeRef::with_config(cfg.clone())
}

fn measure_text_like(
    _n: &NodeRef,
    width: f32,
    width_mode: MeasureMode,
    _height: f32,
    _height_mode: MeasureMode,
) -> Size {
    let mut measured_width = 200.0_f32;
    if width_mode == MeasureMode::AtMost {
        measured_width = measured_width.min(width);
    }
    Size { width: measured_width, height: 20.0 }
}

fn make_test(feature_enabled: bool, body: impl FnOnce(&ConfigRef)) {
    let config = config_new();
    config.borrow_mut().set_experimental_feature_enabled(
        ExperimentalFeature::FixFlexBasisFitContent,
        feature_enabled,
    );
    body(&config);
}

// percentage_height_converges
#[test]
fn percentage_height_converges_false() {
    make_test(false, percentage_height_converges_body);
}
#[test]
fn percentage_height_converges_true() {
    make_test(true, percentage_height_converges_body);
}
fn percentage_height_converges_body(config: &ConfigRef) {
    let root = node_new(config);
    root.set_style_height(300.0);
    root.set_style_width(100.0);

    let container = node_new(config);
    root.insert_child(&container, 0);

    let child = node_new(config);
    child.set_style_height_percent(50.0);
    container.insert_child(&child, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(75.0, child.layout_height());
    assert_float_eq!(150.0, container.layout_height());
}

// percentage_with_flex_grow_converges
#[test]
fn percentage_with_flex_grow_converges_false() {
    make_test(false, percentage_with_flex_grow_converges_body);
}
#[test]
fn percentage_with_flex_grow_converges_true() {
    make_test(true, percentage_with_flex_grow_converges_body);
}
fn percentage_with_flex_grow_converges_body(config: &ConfigRef) {
    let root = node_new(config);
    root.set_style_height(400.0);
    root.set_style_width(100.0);

    let container_a = node_new(config);
    container_a.set_style_flex_grow(1.0);
    root.insert_child(&container_a, 0);

    let child_a = node_new(config);
    child_a.set_style_height_percent(25.0);
    container_a.insert_child(&child_a, 0);

    let container_b = node_new(config);
    container_b.set_style_flex_grow(1.0);
    root.insert_child(&container_b, 1);

    let child_b = node_new(config);
    child_b.set_style_height_percent(50.0);
    container_b.insert_child(&child_b, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(150.0, container_a.layout_height());
    assert_float_eq!(250.0, container_b.layout_height());
}

// flex_shrink_overflow_converges
#[test]
fn flex_shrink_overflow_converges_false() {
    make_test(false, flex_shrink_overflow_converges_body);
}
#[test]
fn flex_shrink_overflow_converges_true() {
    make_test(true, flex_shrink_overflow_converges_body);
}
fn flex_shrink_overflow_converges_body(config: &ConfigRef) {
    let root = node_new(config);
    root.set_style_height(200.0);
    root.set_style_width(100.0);

    let container = node_new(config);
    container.set_style_flex_shrink(1.0);
    root.insert_child(&container, 0);

    let child = node_new(config);
    child.set_style_height_percent(100.0);
    container.insert_child(&child, 0);

    let fixed = node_new(config);
    fixed.set_style_height(150.0);
    root.insert_child(&fixed, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(50.0, container.layout_height());
    assert_float_eq!(150.0, fixed.layout_height());
}

// scroll_avoids_remeasure
#[test]
fn scroll_avoids_remeasure_false() {
    scroll_avoids_remeasure_body(false);
}
#[test]
fn scroll_avoids_remeasure_true() {
    scroll_avoids_remeasure_body(true);
}
fn scroll_avoids_remeasure_body(feature_enabled: bool) {
    let config = config_new();
    config.borrow_mut().set_experimental_feature_enabled(
        ExperimentalFeature::FixFlexBasisFitContent,
        feature_enabled,
    );

    let measure_count = Rc::new(Cell::new(0u32));

    let root = node_new(&config);
    root.set_style_overflow(Overflow::Scroll);
    root.set_style_width(100.0);
    root.set_style_height(500.0);

    let sibling = node_new(&config);
    sibling.set_style_height(100.0);
    root.insert_child(&sibling, 0);

    let wrapper = node_new(&config);
    root.insert_child(&wrapper, 1);

    let inner = node_new(&config);
    wrapper.insert_child(&inner, 0);

    let leaf = node_new(&config);
    {
        let mc = measure_count.clone();
        leaf.set_measure_fn(
            move |_n: &NodeRef, _w: f32, _wm: MeasureMode, _h: f32, _hm: MeasureMode| {
                mc.set(mc.get() + 1);
                Size { width: 50.0, height: 50.0 }
            },
        );
    }
    inner.insert_child(&leaf, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    let first_pass_count = measure_count.get();

    sibling.set_style_height(200.0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    let second_pass_count = measure_count.get() - first_pass_count;

    assert_float_eq!(50.0, leaf.layout_height());

    assert_eq!(0, second_pass_count);
}

// row_direction_unchanged
#[test]
fn row_direction_unchanged_false() {
    make_test(false, row_direction_unchanged_body);
}
#[test]
fn row_direction_unchanged_true() {
    make_test(true, row_direction_unchanged_body);
}
fn row_direction_unchanged_body(config: &ConfigRef) {
    let root = node_new(config);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let container = node_new(config);
    root.insert_child(&container, 0);

    let text = node_new(config);
    text.set_measure_fn(measure_text_like);
    container.insert_child(&text, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(100.0, text.layout_width());
}

// row_scroll_skips_width
#[test]
fn row_scroll_skips_width_false() {
    make_test(false, row_scroll_skips_width_body);
}
#[test]
fn row_scroll_skips_width_true() {
    make_test(true, row_scroll_skips_width_body);
}
fn row_scroll_skips_width_body(config: &ConfigRef) {
    let root = node_new(config);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_overflow(Overflow::Scroll);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let text = node_new(config);
    text.set_measure_fn(measure_text_like);
    root.insert_child(&text, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(200.0, text.layout_width());
}

// Feature toggle invalidates layout cache.
#[test]
fn flex_basis_fit_content_feature_change_invalidates_cache() {
    let config = config_new();
    config.borrow_mut().set_experimental_feature_enabled(
        ExperimentalFeature::FixFlexBasisFitContent,
        false,
    );

    let root = node_new(&config);
    root.set_style_height(300.0);
    root.set_style_width(100.0);

    let container = node_new(&config);
    container.set_style_flex_grow(1.0);
    root.insert_child(&container, 0);

    let child = node_new(&config);
    child.set_style_height_percent(50.0);
    container.insert_child(&child, 0);

    let fixed = node_new(&config);
    fixed.set_style_height(100.0);
    root.insert_child(&fixed, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    let height_before = container.layout_height();

    config.borrow_mut().set_experimental_feature_enabled(
        ExperimentalFeature::FixFlexBasisFitContent,
        true,
    );
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    let height_after = container.layout_height();

    assert_float_eq!(height_before, height_after);
}
