//! Ported from `tests/YGMeasureModeTest.cpp` (upstream).

#[macro_use]
mod common;

use std::cell::RefCell;
use std::rc::Rc;
use yoga::{
    Align, Direction, FlexDirection, MeasureMode, NodeRef, Overflow, Size, YG_UNDEFINED,
};

#[derive(Clone, Copy, Debug)]
struct MeasureConstraint {
    width: f32,
    width_mode: MeasureMode,
    height: f32,
    height_mode: MeasureMode,
}

type Constraints = Rc<RefCell<Vec<MeasureConstraint>>>;

fn install_recording_measure(node: &NodeRef) -> Constraints {
    let constraints: Constraints = Rc::new(RefCell::new(Vec::new()));
    let cs = constraints.clone();
    node.set_measure_fn(
        move |_n: &NodeRef, w: f32, wm: MeasureMode, h: f32, hm: MeasureMode| {
            cs.borrow_mut().push(MeasureConstraint {
                width: w,
                width_mode: wm,
                height: h,
                height_mode: hm,
            });
            // Note: upstream returns `width` for both width and height when
            // height mode is undefined (this appears to be an upstream bug
            // we faithfully replicate).
            Size {
                width: if wm == MeasureMode::Undefined { 10.0 } else { w },
                height: if hm == MeasureMode::Undefined { 10.0 } else { w },
            }
        },
    );
    constraints
}

#[test]
fn exactly_measure_stretched_child_column() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    let constraints = install_recording_measure(&root_child0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let cs = constraints.borrow();
    assert_eq!(1, cs.len());
    assert_float_eq!(100.0, cs[0].width);
    assert_eq!(MeasureMode::Exactly, cs[0].width_mode);
}

#[test]
fn exactly_measure_stretched_child_row() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    let constraints = install_recording_measure(&root_child0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let cs = constraints.borrow();
    assert_eq!(1, cs.len());
    assert_float_eq!(100.0, cs[0].height);
    assert_eq!(MeasureMode::Exactly, cs[0].height_mode);
}

#[test]
fn at_most_main_axis_column() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    let constraints = install_recording_measure(&root_child0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let cs = constraints.borrow();
    assert_eq!(1, cs.len());
    assert_float_eq!(100.0, cs[0].height);
    assert_eq!(MeasureMode::AtMost, cs[0].height_mode);
}

#[test]
fn at_most_cross_axis_column() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    let constraints = install_recording_measure(&root_child0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let cs = constraints.borrow();
    assert_eq!(1, cs.len());
    assert_float_eq!(100.0, cs[0].width);
    assert_eq!(MeasureMode::AtMost, cs[0].width_mode);
}

#[test]
fn at_most_main_axis_row() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    let constraints = install_recording_measure(&root_child0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let cs = constraints.borrow();
    assert_eq!(1, cs.len());
    assert_float_eq!(100.0, cs[0].width);
    assert_eq!(MeasureMode::AtMost, cs[0].width_mode);
}

#[test]
fn at_most_cross_axis_row() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    let constraints = install_recording_measure(&root_child0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let cs = constraints.borrow();
    assert_eq!(1, cs.len());
    assert_float_eq!(100.0, cs[0].height);
    assert_eq!(MeasureMode::AtMost, cs[0].height_mode);
}

#[test]
fn flex_child() {
    let root = NodeRef::new();
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_flex_grow(1.0);
    let constraints = install_recording_measure(&root_child0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let cs = constraints.borrow();
    assert_eq!(2, cs.len());
    assert_float_eq!(100.0, cs[0].height);
    assert_eq!(MeasureMode::AtMost, cs[0].height_mode);

    assert_float_eq!(100.0, cs[1].height);
    assert_eq!(MeasureMode::Exactly, cs[1].height_mode);
}

#[test]
fn flex_child_with_flex_basis() {
    let root = NodeRef::new();
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_basis(0.0);
    let constraints = install_recording_measure(&root_child0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let cs = constraints.borrow();
    assert_eq!(1, cs.len());
    assert_float_eq!(100.0, cs[0].height);
    assert_eq!(MeasureMode::Exactly, cs[0].height_mode);
}

#[test]
fn overflow_scroll_column() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_overflow(Overflow::Scroll);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = NodeRef::new();
    let constraints = install_recording_measure(&root_child0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let cs = constraints.borrow();
    assert_eq!(1, cs.len());
    assert_float_eq!(100.0, cs[0].width);
    assert_eq!(MeasureMode::AtMost, cs[0].width_mode);

    assert!(yoga::float_is_undefined(cs[0].height));
    assert_eq!(MeasureMode::Undefined, cs[0].height_mode);
}

#[test]
fn overflow_scroll_row() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_overflow(Overflow::Scroll);
    root.set_style_height(100.0);
    root.set_style_width(100.0);

    let root_child0 = NodeRef::new();
    let constraints = install_recording_measure(&root_child0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let cs = constraints.borrow();
    assert_eq!(1, cs.len());
    assert!(yoga::float_is_undefined(cs[0].width));
    assert_eq!(MeasureMode::Undefined, cs[0].width_mode);

    assert_float_eq!(100.0, cs[0].height);
    assert_eq!(MeasureMode::AtMost, cs[0].height_mode);
}
