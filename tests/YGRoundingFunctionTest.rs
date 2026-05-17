//! Ported from `tests/YGRoundingFunctionTest.cpp`.

#[macro_use]
mod common;

use yoga::algorithm::round_value_to_pixel_grid;
use yoga::{Direction, Edge, MeasureMode, NodeRef, Size, YG_UNDEFINED};

#[test]
fn rounding_value() {
    // Whole numbers
    assert_float_eq!(6.0, round_value_to_pixel_grid(6.000001, 2.0, false, false));
    assert_float_eq!(6.0, round_value_to_pixel_grid(6.000001, 2.0, true, false));
    assert_float_eq!(6.0, round_value_to_pixel_grid(6.000001, 2.0, false, true));
    assert_float_eq!(6.0, round_value_to_pixel_grid(5.999999, 2.0, false, false));
    assert_float_eq!(6.0, round_value_to_pixel_grid(5.999999, 2.0, true, false));
    assert_float_eq!(6.0, round_value_to_pixel_grid(5.999999, 2.0, false, true));

    // Negative whole numbers
    assert_float_eq!(-6.0, round_value_to_pixel_grid(-6.000001, 2.0, false, false));
    assert_float_eq!(-6.0, round_value_to_pixel_grid(-6.000001, 2.0, true, false));
    assert_float_eq!(-6.0, round_value_to_pixel_grid(-6.000001, 2.0, false, true));
    assert_float_eq!(-6.0, round_value_to_pixel_grid(-5.999999, 2.0, false, false));
    assert_float_eq!(-6.0, round_value_to_pixel_grid(-5.999999, 2.0, true, false));
    assert_float_eq!(-6.0, round_value_to_pixel_grid(-5.999999, 2.0, false, true));

    // Fractional numbers
    assert_float_eq!(6.0, round_value_to_pixel_grid(6.01, 2.0, false, false));
    assert_float_eq!(6.5, round_value_to_pixel_grid(6.01, 2.0, true, false));
    assert_float_eq!(6.0, round_value_to_pixel_grid(6.01, 2.0, false, true));
    assert_float_eq!(6.0, round_value_to_pixel_grid(5.99, 2.0, false, false));
    assert_float_eq!(6.0, round_value_to_pixel_grid(5.99, 2.0, true, false));
    assert_float_eq!(5.5, round_value_to_pixel_grid(5.99, 2.0, false, true));

    // Negative fractional
    assert_float_eq!(-6.0, round_value_to_pixel_grid(-6.01, 2.0, false, false));
    assert_float_eq!(-6.0, round_value_to_pixel_grid(-6.01, 2.0, true, false));
    assert_float_eq!(-6.5, round_value_to_pixel_grid(-6.01, 2.0, false, true));
    assert_float_eq!(-6.0, round_value_to_pixel_grid(-5.99, 2.0, false, false));
    assert_float_eq!(-5.5, round_value_to_pixel_grid(-5.99, 2.0, true, false));
    assert_float_eq!(-6.0, round_value_to_pixel_grid(-5.99, 2.0, false, true));

    // Halfway values
    assert_float_eq!(-3.0, round_value_to_pixel_grid(-3.5, 1.0, false, false));
    assert_float_eq!(-3.0, round_value_to_pixel_grid(-3.4, 1.0, false, false));
    assert_float_eq!(-4.0, round_value_to_pixel_grid(-3.6, 1.0, false, false));
    assert_float_eq!(-3.0, round_value_to_pixel_grid(-3.499999, 1.0, false, false));
    assert_float_eq!(-3.0, round_value_to_pixel_grid(-3.500001, 1.0, false, false));
    assert_float_eq!(-4.0, round_value_to_pixel_grid(-3.5001, 1.0, false, false));

    assert_float_eq!(-3.0, round_value_to_pixel_grid(-3.5, 1.0, true, false));
    assert_float_eq!(-3.0, round_value_to_pixel_grid(-3.4, 1.0, true, false));
    assert_float_eq!(-3.0, round_value_to_pixel_grid(-3.6, 1.0, true, false));
    assert_float_eq!(-3.0, round_value_to_pixel_grid(-3.499999, 1.0, true, false));
    assert_float_eq!(-3.0, round_value_to_pixel_grid(-3.500001, 1.0, true, false));
    assert_float_eq!(-3.0, round_value_to_pixel_grid(-3.5001, 1.0, true, false));
    assert_float_eq!(-3.0, round_value_to_pixel_grid(-3.00001, 1.0, true, false));
    assert_float_eq!(-3.0, round_value_to_pixel_grid(-3.0, 1.0, true, false));

    assert_float_eq!(-4.0, round_value_to_pixel_grid(-3.5, 1.0, false, true));
    assert_float_eq!(-4.0, round_value_to_pixel_grid(-3.4, 1.0, false, true));
    assert_float_eq!(-4.0, round_value_to_pixel_grid(-3.6, 1.0, false, true));
    assert_float_eq!(-4.0, round_value_to_pixel_grid(-3.499999, 1.0, false, true));
    assert_float_eq!(-4.0, round_value_to_pixel_grid(-3.500001, 1.0, false, true));
    assert_float_eq!(-4.0, round_value_to_pixel_grid(-3.5001, 1.0, false, true));
    assert_float_eq!(-3.0, round_value_to_pixel_grid(-3.00001, 1.0, false, true));
    assert_float_eq!(-3.0, round_value_to_pixel_grid(-3.0, 1.0, false, true));

    // NaN inputs produce NaN
    assert!(round_value_to_pixel_grid(f64::NAN, 1.5, false, false).is_nan());
    assert!(round_value_to_pixel_grid(1.5, f64::NAN, false, false).is_nan());
    assert!(round_value_to_pixel_grid(f64::NAN, f64::NAN, false, false).is_nan());
}

fn measure_text(_n: &NodeRef, _w: f32, _wm: MeasureMode, _h: f32, _hm: MeasureMode) -> Size {
    Size { width: 10.0, height: 10.0 }
}

#[test]
fn consistent_rounding_during_repeated_layouts() {
    // Regression test for https://github.com/facebook/yoga/issues/824
    let config = yoga::config::new_config();
    config.borrow_mut().set_point_scale_factor(2.0);

    let root = NodeRef::with_config(config.clone());
    root.set_style_margin(Edge::Top, -1.49);
    root.set_style_width(500.0);
    root.set_style_height(500.0);

    let node0 = NodeRef::with_config(config.clone());
    root.insert_child(&node0, 0);

    let node1 = NodeRef::with_config(config.clone());
    node1.set_measure_fn(measure_text);
    node0.insert_child(&node1, 0);

    for i in 0..5 {
        root.set_style_margin(Edge::Left, (i + 1) as f32);
        root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
        assert_float_eq!(10.0, node1.layout_height());
    }
}

#[test]
fn per_node_point_scale_factor() {
    let config1 = yoga::config::new_config();
    config1.borrow_mut().set_point_scale_factor(2.0);
    let config2 = yoga::config::new_config();
    config2.borrow_mut().set_point_scale_factor(1.0);
    let config3 = yoga::config::new_config();
    config3.borrow_mut().set_point_scale_factor(0.5);

    let root = NodeRef::with_config(config1);
    root.set_style_width(11.5);
    root.set_style_height(11.5);

    let node0 = NodeRef::with_config(config2);
    node0.set_style_width(9.5);
    node0.set_style_height(9.5);
    root.insert_child(&node0, 0);

    let node1 = NodeRef::with_config(config3);
    node1.set_style_width(7.0);
    node1.set_style_height(7.0);
    node0.insert_child(&node1, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(root.layout_width(), 11.5);
    assert_eq!(root.layout_height(), 11.5);
    assert_eq!(node0.layout_width(), 10.0);
    assert_eq!(node0.layout_height(), 10.0);
    assert_eq!(node1.layout_width(), 8.0);
    assert_eq!(node1.layout_height(), 8.0);
}

#[test]
fn raw_layout_dimensions() {
    let config = yoga::config::new_config();
    config.borrow_mut().set_point_scale_factor(0.5);

    let root = NodeRef::with_config(config);
    root.set_style_width(11.5);
    root.set_style_height(9.5);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(root.layout_width(), 12.0);
    assert_eq!(root.layout_height(), 10.0);
    assert_eq!(root.layout_raw_width(), 11.5);
    assert_eq!(root.layout_raw_height(), 9.5);
}
