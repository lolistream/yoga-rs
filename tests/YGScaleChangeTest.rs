//! Ported from `tests/YGScaleChangeTest.cpp`.

#[macro_use]
mod common;

use std::sync::atomic::{AtomicU32, Ordering};
use yoga::{Align, Direction, Errata, FlexDirection, MeasureMode, NodeRef, Size, YG_UNDEFINED};

#[test]
fn scale_change_invalidates_layout() {
    let config = yoga::config::new_config();

    let root = NodeRef::with_config(config.clone());
    config.borrow_mut().set_point_scale_factor(1.0);

    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(50.0);
    root.set_style_height(50.0);

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_style_flex_grow(1.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::with_config(config.clone());
    root_child1.set_style_flex_grow(1.0);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(25.0, root_child1.layout_left());

    config.borrow_mut().set_point_scale_factor(1.5);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert_float_eq!(0.0, root_child0.layout_left());
    // Left should change due to pixel alignment of new scale factor
    assert_float_eq!(25.333334, root_child1.layout_left());
}

#[test]
fn errata_config_change_relayout() {
    // Mirrors `tests/YGScaleChangeTest.cpp::errata_config_change_relayout`.
    let config = yoga::config::new_config();
    config.borrow_mut().set_errata(Errata::STRETCH_FLEX_BASIS);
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

    config.borrow_mut().set_errata(Errata::NONE);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(500, root.layout_width());
    assert_float_eq!(500, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(500, root_child0.layout_width());
    // Without the errata, the height collapses to 0.
    assert_float_eq!(0, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0.layout_height());

    assert_float_eq!(0, root_child0_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0_child0.layout_top());
    assert_float_eq!(0, root_child0_child0_child0.layout_width());
    assert_float_eq!(0, root_child0_child0_child0.layout_height());
}

#[test]
fn setting_compatible_config_maintains_layout_cache() {
    // Mirrors `tests/YGScaleChangeTest.cpp::setting_compatible_config_maintains_layout_cache`.
    static MEASURE_CALL_COUNT: AtomicU32 = AtomicU32::new(0);
    MEASURE_CALL_COUNT.store(0, Ordering::SeqCst);

    fn measure_custom(_: &NodeRef, _: f32, _: MeasureMode, _: f32, _: MeasureMode) -> Size {
        MEASURE_CALL_COUNT.fetch_add(1, Ordering::SeqCst);
        Size { width: 25.0, height: 25.0 }
    }

    let config = yoga::config::new_config();
    let root = NodeRef::with_config(config.clone());
    config.borrow_mut().set_point_scale_factor(1.0);

    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(50.0);
    root.set_style_height(50.0);

    let root_child0 = NodeRef::with_config(config.clone());
    assert_eq!(0, MEASURE_CALL_COUNT.load(Ordering::SeqCst));

    root_child0.set_measure_fn(measure_custom);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::with_config(config.clone());
    root_child1.set_style_flex_grow(1.0);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert_eq!(1, MEASURE_CALL_COUNT.load(Ordering::SeqCst));
    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(25.0, root_child1.layout_left());

    let config2 = yoga::config::new_config();
    config2.borrow_mut().set_point_scale_factor(1.0);
    config2.borrow_mut().set_point_scale_factor(1.5);
    config2.borrow_mut().set_point_scale_factor(1.0);

    root.set_config(config2.clone());
    root_child0.set_config(config2.clone());
    root_child1.set_config(config2.clone());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    // Measure should not be called again — config is functionally identical so
    // the layout cache should hold.
    assert_eq!(1, MEASURE_CALL_COUNT.load(Ordering::SeqCst));
    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(25.0, root_child1.layout_left());
}
