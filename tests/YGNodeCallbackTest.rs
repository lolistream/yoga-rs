//! Ported from `tests/YGNodeCallbackTest.cpp` (upstream).

#[macro_use]
mod common;

use yoga::{MeasureMode, NodeRef, Size};

#[test]
fn has_measure_func_initial() {
    let n = NodeRef::new();
    assert!(!n.has_measure_fn());
}

#[test]
fn has_measure_func_with_measure_fn() {
    let n = NodeRef::new();
    n.set_measure_fn(
        |_n: &NodeRef, _w: f32, _wm: MeasureMode, _h: f32, _hm: MeasureMode| Size {
            width: 0.0,
            height: 0.0,
        },
    );
    assert!(n.has_measure_fn());
}

#[test]
fn measure_with_measure_fn() {
    let n = NodeRef::new();

    n.set_measure_fn(
        |_n: &NodeRef, w: f32, wm: MeasureMode, h: f32, hm: MeasureMode| Size {
            width: w * (wm as u8 as f32),
            height: h / (hm as u8 as f32),
        },
    );

    let s = n.measure(23.0, MeasureMode::Exactly, 24.0, MeasureMode::AtMost);
    assert_float_eq!(23.0, s.width);
    assert_float_eq!(12.0, s.height);
}

#[test]
fn has_measure_func_after_unset() {
    let n = NodeRef::new();
    n.set_measure_fn(
        |_n: &NodeRef, _w: f32, _wm: MeasureMode, _h: f32, _hm: MeasureMode| Size {
            width: 0.0,
            height: 0.0,
        },
    );

    n.clear_measure_fn();
    assert!(!n.has_measure_fn());
}

#[test]
fn has_baseline_func_initial() {
    let n = NodeRef::new();
    assert!(!n.has_baseline_fn());
}

#[test]
fn has_baseline_func_with_baseline_fn() {
    let n = NodeRef::new();
    n.set_baseline_fn(|_n: &NodeRef, _w: f32, _h: f32| 0.0);
    assert!(n.has_baseline_fn());
}

#[test]
fn baseline_with_baseline_fn() {
    let n = NodeRef::new();
    n.set_baseline_fn(|_n: &NodeRef, w: f32, h: f32| w + h);

    assert_float_eq!(3.75, n.baseline(1.25, 2.5));
}

#[test]
fn has_baseline_func_after_unset() {
    let n = NodeRef::new();
    n.set_baseline_fn(|_n: &NodeRef, _w: f32, _h: f32| 0.0);

    n.clear_baseline_fn();
    assert!(!n.has_baseline_fn());
}
