//! Ported from `tests/YGRoundingMeasureFuncTest.cpp` (upstream).

#[macro_use]
mod common;

use yoga::{ConfigRef, Direction, Edge, MeasureMode, NodeRef, PositionType, Size, YG_UNDEFINED};

fn config_new() -> ConfigRef {
    yoga::config::new_config()
}
fn node_new(cfg: &ConfigRef) -> NodeRef {
    NodeRef::with_config(cfg.clone())
}

fn measure_floor(
    _n: &NodeRef,
    _w: f32,
    _wm: MeasureMode,
    _h: f32,
    _hm: MeasureMode,
) -> Size {
    Size { width: 10.2, height: 10.2 }
}

fn measure_ceil(
    _n: &NodeRef,
    _w: f32,
    _wm: MeasureMode,
    _h: f32,
    _hm: MeasureMode,
) -> Size {
    Size { width: 10.5, height: 10.5 }
}

fn measure_fractial(
    _n: &NodeRef,
    _w: f32,
    _wm: MeasureMode,
    _h: f32,
    _hm: MeasureMode,
) -> Size {
    Size { width: 0.5, height: 0.5 }
}

#[test]
fn rounding_feature_with_custom_measure_func_floor() {
    let config = config_new();
    let root = node_new(&config);

    let root_child0 = node_new(&config);
    root_child0.set_measure_fn(measure_floor);
    root.insert_child(&root_child0, 0);

    config.borrow_mut().set_point_scale_factor(0.0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(10.2, root_child0.layout_width());
    assert_float_eq!(10.2, root_child0.layout_height());

    config.borrow_mut().set_point_scale_factor(1.0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(11.0, root_child0.layout_width());
    assert_float_eq!(11.0, root_child0.layout_height());

    config.borrow_mut().set_point_scale_factor(2.0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(10.5, root_child0.layout_width());
    assert_float_eq!(10.5, root_child0.layout_height());

    config.borrow_mut().set_point_scale_factor(4.0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(10.25, root_child0.layout_width());
    assert_float_eq!(10.25, root_child0.layout_height());

    config.borrow_mut().set_point_scale_factor(1.0 / 3.0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(12.0, root_child0.layout_width());
    assert_float_eq!(12.0, root_child0.layout_height());
}

#[test]
fn rounding_feature_with_custom_measure_func_ceil() {
    let config = config_new();
    let root = node_new(&config);

    let root_child0 = node_new(&config);
    root_child0.set_measure_fn(measure_ceil);
    root.insert_child(&root_child0, 0);

    config.borrow_mut().set_point_scale_factor(1.0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(11.0, root_child0.layout_width());
    assert_float_eq!(11.0, root_child0.layout_height());
}

#[test]
fn rounding_feature_with_custom_measure_and_fractial_matching_scale() {
    let config = config_new();
    let root = node_new(&config);
    root.set_style_position_type(PositionType::Absolute);

    let root_child0 = node_new(&config);
    root_child0.set_style_position(Edge::Left, 73.625);
    root_child0.set_style_position_type(PositionType::Relative);
    root_child0.set_measure_fn(measure_fractial);
    root.insert_child(&root_child0, 0);

    config.borrow_mut().set_point_scale_factor(2.0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.5, root_child0.layout_width());
    assert_float_eq!(0.5, root_child0.layout_height());
    assert_float_eq!(73.5, root_child0.layout_left());
}
