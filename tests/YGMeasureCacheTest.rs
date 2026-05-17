//! Ported from `tests/YGMeasureCacheTest.cpp` (upstream).

#[macro_use]
mod common;

use std::cell::Cell;
use std::rc::Rc;
use yoga::{
    Align, Direction, Edge, FlexDirection, MeasureMode, NodeRef, Size, YG_UNDEFINED,
};

#[test]
fn measure_once_single_flexible_child() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let measure_count = Rc::new(Cell::new(0i32));

    let root_child0 = NodeRef::new();
    {
        let mc = measure_count.clone();
        root_child0.set_measure_fn(
            move |_n: &NodeRef, w: f32, wm: MeasureMode, h: f32, hm: MeasureMode| {
                mc.set(mc.get() + 1);
                Size {
                    width: if wm == MeasureMode::Undefined { 10.0 } else { w },
                    height: if hm == MeasureMode::Undefined { 10.0 } else { h },
                }
            },
        );
    }
    root_child0.set_style_flex_grow(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(1, measure_count.get());
}

fn install_measure_min(node: &NodeRef) -> Rc<Cell<i32>> {
    let count = Rc::new(Cell::new(0i32));
    let mc = count.clone();
    node.set_measure_fn(
        move |_n: &NodeRef, w: f32, wm: MeasureMode, h: f32, hm: MeasureMode| {
            mc.set(mc.get() + 1);
            Size {
                width: if wm == MeasureMode::Undefined
                    || (wm == MeasureMode::AtMost && w > 10.0)
                {
                    10.0
                } else {
                    w
                },
                height: if hm == MeasureMode::Undefined
                    || (hm == MeasureMode::AtMost && h > 10.0)
                {
                    10.0
                } else {
                    h
                },
            }
        },
    );
    count
}

#[test]
fn remeasure_with_same_exact_width_larger_than_needed_height() {
    let root = NodeRef::new();

    let root_child0 = NodeRef::new();
    let measure_count = install_measure_min(&root_child0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(100.0, 100.0, Direction::LTR);
    root.calculate_layout(100.0, 50.0, Direction::LTR);

    assert_eq!(1, measure_count.get());
}

#[test]
fn remeasure_with_same_atmost_width_larger_than_needed_height() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);

    let root_child0 = NodeRef::new();
    let measure_count = install_measure_min(&root_child0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(100.0, 100.0, Direction::LTR);
    root.calculate_layout(100.0, 50.0, Direction::LTR);

    assert_eq!(1, measure_count.get());
}

#[test]
fn remeasure_with_computed_width_larger_than_needed_height() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);

    let root_child0 = NodeRef::new();
    let measure_count = install_measure_min(&root_child0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(100.0, 100.0, Direction::LTR);
    root.set_style_align_items(Align::Stretch);
    root.calculate_layout(10.0, 50.0, Direction::LTR);

    assert_eq!(1, measure_count.get());
}

#[test]
fn remeasure_with_atmost_computed_width_undefined_height() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);

    let root_child0 = NodeRef::new();
    let measure_count = install_measure_min(&root_child0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(100.0, YG_UNDEFINED, Direction::LTR);
    root.calculate_layout(10.0, YG_UNDEFINED, Direction::LTR);

    assert_eq!(1, measure_count.get());
}

#[test]
fn remeasure_with_already_measured_value_smaller_but_still_float_equal() {
    let root = NodeRef::new();
    root.set_style_width(288.0);
    root.set_style_height(288.0);
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = NodeRef::new();
    root_child0.set_style_padding(Edge::All, 2.88);
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root.insert_child(&root_child0, 0);

    let measure_count = Rc::new(Cell::new(0i32));

    let root_child0_child0 = NodeRef::new();
    {
        let mc = measure_count.clone();
        root_child0_child0.set_measure_fn(
            move |_n: &NodeRef, _w: f32, _wm: MeasureMode, _h: f32, _hm: MeasureMode| {
                mc.set(mc.get() + 1);
                Size { width: 84.0, height: 49.0 }
            },
        );
    }
    root_child0.insert_child(&root_child0_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(1, measure_count.get());
}
