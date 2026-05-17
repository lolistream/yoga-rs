//! Ported from `tests/YGMeasureTest.cpp` (upstream).

#[macro_use]
mod common;

use std::cell::Cell;
use std::rc::Rc;

use yoga::{
    Align, BoxSizing, Direction, Edge, FlexDirection, Justify, MeasureMode, NodeRef, Size,
    YG_UNDEFINED,
};

fn install_counter(node: &NodeRef) -> Rc<Cell<i32>> {
    let counter = Rc::new(Cell::new(0i32));
    let mc = counter.clone();
    node.set_measure_fn(
        move |_n: &NodeRef, _w: f32, _wm: MeasureMode, _h: f32, _hm: MeasureMode| {
            mc.set(mc.get() + 1);
            Size { width: 10.0, height: 10.0 }
        },
    );
    counter
}

fn simulate_wrapping_text(
    _n: &NodeRef,
    width: f32,
    width_mode: MeasureMode,
    _h: f32,
    _hm: MeasureMode,
) -> Size {
    if width_mode == MeasureMode::Undefined || width >= 68.0 {
        return Size { width: 68.0, height: 16.0 };
    }
    Size { width: 50.0, height: 32.0 }
}

fn measure_assert_negative(
    _n: &NodeRef,
    width: f32,
    _wm: MeasureMode,
    height: f32,
    _hm: MeasureMode,
) -> Size {
    assert!(width >= 0.0);
    assert!(height >= 0.0);
    Size { width: 0.0, height: 0.0 }
}

fn measure_90_10(
    _n: &NodeRef,
    _w: f32,
    _wm: MeasureMode,
    _h: f32,
    _hm: MeasureMode,
) -> Size {
    Size { width: 90.0, height: 10.0 }
}

fn measure_100_100(
    _n: &NodeRef,
    _w: f32,
    _wm: MeasureMode,
    _h: f32,
    _hm: MeasureMode,
) -> Size {
    Size { width: 100.0, height: 100.0 }
}

fn install_half_width_height(node: &NodeRef) -> Rc<Cell<i32>> {
    let counter = Rc::new(Cell::new(0i32));
    let mc = counter.clone();
    node.set_measure_fn(
        move |_n: &NodeRef, w: f32, _wm: MeasureMode, h: f32, _hm: MeasureMode| {
            mc.set(mc.get() + 1);
            Size { width: 0.5 * w, height: 0.5 * h }
        },
    );
    counter
}

#[test]
fn dont_measure_single_grow_shrink_child() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    let measure_count = install_counter(&root_child0);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_shrink(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0, measure_count.get());
}

#[test]
fn measure_absolute_child_with_no_constraints() {
    let root = NodeRef::new();

    let root_child0 = NodeRef::new();
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = NodeRef::new();
    root_child0_child0.set_style_position_type(yoga::PositionType::Absolute);
    let measure_count = install_counter(&root_child0_child0);
    root_child0.insert_child(&root_child0_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(1, measure_count.get());
}

#[test]
fn dont_measure_when_min_equals_max() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    let measure_count = install_counter(&root_child0);
    root_child0.set_style_min_width(10.0);
    root_child0.set_style_max_width(10.0);
    root_child0.set_style_min_height(10.0);
    root_child0.set_style_max_height(10.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0, measure_count.get());
    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(10.0, root_child0.layout_width());
    assert_float_eq!(10.0, root_child0.layout_height());
}

#[test]
fn dont_measure_when_min_equals_max_percentages() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    let measure_count = install_counter(&root_child0);
    root_child0.set_style_min_width_percent(10.0);
    root_child0.set_style_max_width_percent(10.0);
    root_child0.set_style_min_height_percent(10.0);
    root_child0.set_style_max_height_percent(10.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0, measure_count.get());
    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(10.0, root_child0.layout_width());
    assert_float_eq!(10.0, root_child0.layout_height());
}

#[test]
fn measure_nodes_with_margin_auto_and_stretch() {
    let root = NodeRef::new();
    root.set_style_width(500.0);
    root.set_style_height(500.0);

    let root_child0 = NodeRef::new();
    let _ = install_counter(&root_child0);
    root_child0.set_style_margin_auto(Edge::Left);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(490, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(10, root_child0.layout_width());
    assert_float_eq!(10, root_child0.layout_height());
}

#[test]
fn dont_measure_when_min_equals_max_mixed_width_percent() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    let measure_count = install_counter(&root_child0);
    root_child0.set_style_min_width_percent(10.0);
    root_child0.set_style_max_width_percent(10.0);
    root_child0.set_style_min_height(10.0);
    root_child0.set_style_max_height(10.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0, measure_count.get());
    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(10.0, root_child0.layout_width());
    assert_float_eq!(10.0, root_child0.layout_height());
}

#[test]
fn dont_measure_when_min_equals_max_mixed_height_percent() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    let measure_count = install_counter(&root_child0);
    root_child0.set_style_min_width(10.0);
    root_child0.set_style_max_width(10.0);
    root_child0.set_style_min_height_percent(10.0);
    root_child0.set_style_max_height_percent(10.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0, measure_count.get());
    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(10.0, root_child0.layout_width());
    assert_float_eq!(10.0, root_child0.layout_height());
}

#[test]
fn measure_enough_size_should_be_in_single_line() {
    let root = NodeRef::new();
    root.set_style_width(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_align_self(Align::FlexStart);
    root_child0.set_measure_fn(simulate_wrapping_text);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(68.0, root_child0.layout_width());
    assert_float_eq!(16.0, root_child0.layout_height());
}

#[test]
fn measure_not_enough_size_should_wrap() {
    let root = NodeRef::new();
    root.set_style_width(55.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_align_self(Align::FlexStart);
    root_child0.set_measure_fn(simulate_wrapping_text);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(32.0, root_child0.layout_height());
}

#[test]
fn measure_zero_space_should_grow() {
    let root = NodeRef::new();
    root.set_style_height(200.0);
    root.set_style_flex_direction(FlexDirection::Column);
    root.set_style_flex_grow(0.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_flex_direction(FlexDirection::Column);
    root_child0.set_style_padding(Edge::All, 100.0);
    let _ = install_counter(&root_child0);

    root.insert_child(&root_child0, 0);

    root.calculate_layout(282.0, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(282.0, root_child0.layout_width());
    assert_float_eq!(0.0, root_child0.layout_top());
}

#[test]
fn measure_flex_direction_row_and_padding() {
    let config = yoga::config::new_config();

    let root = NodeRef::with_config(config.clone());
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_padding(Edge::Left, 25.0);
    root.set_style_padding(Edge::Top, 25.0);
    root.set_style_padding(Edge::Right, 25.0);
    root.set_style_padding(Edge::Bottom, 25.0);
    root.set_style_width(50.0);
    root.set_style_height(50.0);

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_measure_fn(simulate_wrapping_text);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::with_config(config.clone());
    root_child1.set_style_width(5.0);
    root_child1.set_style_height(5.0);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(50.0, root.layout_width());
    assert_float_eq!(50.0, root.layout_height());

    assert_float_eq!(25.0, root_child0.layout_left());
    assert_float_eq!(25.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(0.0, root_child0.layout_height());

    assert_float_eq!(75.0, root_child1.layout_left());
    assert_float_eq!(25.0, root_child1.layout_top());
    assert_float_eq!(5.0, root_child1.layout_width());
    assert_float_eq!(5.0, root_child1.layout_height());
}

#[test]
fn measure_flex_direction_column_and_padding() {
    let config = yoga::config::new_config();

    let root = NodeRef::with_config(config.clone());
    root.set_style_margin(Edge::Top, 20.0);
    root.set_style_padding(Edge::All, 25.0);
    root.set_style_width(50.0);
    root.set_style_height(50.0);

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_measure_fn(simulate_wrapping_text);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::with_config(config.clone());
    root_child1.set_style_width(5.0);
    root_child1.set_style_height(5.0);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(20.0, root.layout_top());
    assert_float_eq!(50.0, root.layout_width());
    assert_float_eq!(50.0, root.layout_height());

    assert_float_eq!(25.0, root_child0.layout_left());
    assert_float_eq!(25.0, root_child0.layout_top());
    assert_float_eq!(0.0, root_child0.layout_width());
    assert_float_eq!(32.0, root_child0.layout_height());

    assert_float_eq!(25.0, root_child1.layout_left());
    assert_float_eq!(57.0, root_child1.layout_top());
    assert_float_eq!(5.0, root_child1.layout_width());
    assert_float_eq!(5.0, root_child1.layout_height());
}

#[test]
fn measure_flex_direction_row_no_padding() {
    let config = yoga::config::new_config();

    let root = NodeRef::with_config(config.clone());
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_margin(Edge::Top, 20.0);
    root.set_style_width(50.0);
    root.set_style_height(50.0);

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_measure_fn(simulate_wrapping_text);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::with_config(config.clone());
    root_child1.set_style_width(5.0);
    root_child1.set_style_height(5.0);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(20.0, root.layout_top());
    assert_float_eq!(50.0, root.layout_width());
    assert_float_eq!(50.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    assert_float_eq!(50.0, root_child1.layout_left());
    assert_float_eq!(0.0, root_child1.layout_top());
    assert_float_eq!(5.0, root_child1.layout_width());
    assert_float_eq!(5.0, root_child1.layout_height());
}

#[test]
fn measure_flex_direction_row_no_padding_align_items_flexstart() {
    let config = yoga::config::new_config();

    let root = NodeRef::with_config(config.clone());
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_margin(Edge::Top, 20.0);
    root.set_style_width(50.0);
    root.set_style_height(50.0);
    root.set_style_align_items(Align::FlexStart);

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_measure_fn(simulate_wrapping_text);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::with_config(config.clone());
    root_child1.set_style_width(5.0);
    root_child1.set_style_height(5.0);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(20.0, root.layout_top());
    assert_float_eq!(50.0, root.layout_width());
    assert_float_eq!(50.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(32.0, root_child0.layout_height());

    assert_float_eq!(50.0, root_child1.layout_left());
    assert_float_eq!(0.0, root_child1.layout_top());
    assert_float_eq!(5.0, root_child1.layout_width());
    assert_float_eq!(5.0, root_child1.layout_height());
}

#[test]
fn measure_with_fixed_size() {
    let config = yoga::config::new_config();

    let root = NodeRef::with_config(config.clone());
    root.set_style_margin(Edge::Top, 20.0);
    root.set_style_padding(Edge::All, 25.0);
    root.set_style_width(50.0);
    root.set_style_height(50.0);

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_measure_fn(simulate_wrapping_text);
    root_child0.set_style_width(10.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::with_config(config.clone());
    root_child1.set_style_width(5.0);
    root_child1.set_style_height(5.0);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(20.0, root.layout_top());
    assert_float_eq!(50.0, root.layout_width());
    assert_float_eq!(50.0, root.layout_height());

    assert_float_eq!(25.0, root_child0.layout_left());
    assert_float_eq!(25.0, root_child0.layout_top());
    assert_float_eq!(10.0, root_child0.layout_width());
    assert_float_eq!(10.0, root_child0.layout_height());

    assert_float_eq!(25.0, root_child1.layout_left());
    assert_float_eq!(35.0, root_child1.layout_top());
    assert_float_eq!(5.0, root_child1.layout_width());
    assert_float_eq!(5.0, root_child1.layout_height());
}

#[test]
fn measure_with_flex_shrink() {
    let config = yoga::config::new_config();

    let root = NodeRef::with_config(config.clone());
    root.set_style_margin(Edge::Top, 20.0);
    root.set_style_padding(Edge::All, 25.0);
    root.set_style_width(50.0);
    root.set_style_height(50.0);

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_measure_fn(simulate_wrapping_text);
    root_child0.set_style_flex_shrink(1.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::with_config(config.clone());
    root_child1.set_style_width(5.0);
    root_child1.set_style_height(5.0);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(20.0, root.layout_top());
    assert_float_eq!(50.0, root.layout_width());
    assert_float_eq!(50.0, root.layout_height());

    assert_float_eq!(25.0, root_child0.layout_left());
    assert_float_eq!(25.0, root_child0.layout_top());
    assert_float_eq!(0.0, root_child0.layout_width());
    assert_float_eq!(0.0, root_child0.layout_height());

    assert_float_eq!(25.0, root_child1.layout_left());
    assert_float_eq!(25.0, root_child1.layout_top());
    assert_float_eq!(5.0, root_child1.layout_width());
    assert_float_eq!(5.0, root_child1.layout_height());
}

#[test]
fn measure_no_padding() {
    let config = yoga::config::new_config();

    let root = NodeRef::with_config(config.clone());
    root.set_style_margin(Edge::Top, 20.0);
    root.set_style_width(50.0);
    root.set_style_height(50.0);

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_measure_fn(simulate_wrapping_text);
    root_child0.set_style_flex_shrink(1.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::with_config(config.clone());
    root_child1.set_style_width(5.0);
    root_child1.set_style_height(5.0);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(20.0, root.layout_top());
    assert_float_eq!(50.0, root.layout_width());
    assert_float_eq!(50.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(32.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child1.layout_left());
    assert_float_eq!(32.0, root_child1.layout_top());
    assert_float_eq!(5.0, root_child1.layout_width());
    assert_float_eq!(5.0, root_child1.layout_height());
}

#[test]
#[should_panic]
fn cannot_add_child_to_node_with_measure_func() {
    let root = NodeRef::new();
    root.set_measure_fn(
        |_n: &NodeRef, _w: f32, _wm: MeasureMode, _h: f32, _hm: MeasureMode| Size {
            width: 10.0,
            height: 10.0,
        },
    );

    let root_child0 = NodeRef::new();
    root.insert_child(&root_child0, 0);
}

#[test]
#[should_panic]
fn cannot_add_nonnull_measure_func_to_non_leaf_node() {
    let root = NodeRef::new();
    let root_child0 = NodeRef::new();
    root.insert_child(&root_child0, 0);
    root.set_measure_fn(
        |_n: &NodeRef, _w: f32, _wm: MeasureMode, _h: f32, _hm: MeasureMode| Size {
            width: 10.0,
            height: 10.0,
        },
    );
}

#[test]
fn can_nullify_measure_func_on_any_node() {
    let root = NodeRef::new();
    root.insert_child(&NodeRef::new(), 0);
    root.clear_measure_fn();
    assert!(!root.has_measure_fn());
}

#[test]
fn cant_call_negative_measure() {
    let config = yoga::config::new_config();

    let root = NodeRef::with_config(config.clone());
    root.set_style_flex_direction(FlexDirection::Column);
    root.set_style_width(50.0);
    root.set_style_height(10.0);

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_measure_fn(measure_assert_negative);
    root_child0.set_style_margin(Edge::Top, 20.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
}

#[test]
fn cant_call_negative_measure_horizontal() {
    let config = yoga::config::new_config();

    let root = NodeRef::with_config(config.clone());
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(10.0);
    root.set_style_height(20.0);

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_measure_fn(measure_assert_negative);
    root_child0.set_style_margin(Edge::Start, 20.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
}

#[test]
fn percent_with_text_node() {
    let config = yoga::config::new_config();

    let root = NodeRef::with_config(config.clone());
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_justify_content(Justify::SpaceBetween);
    root.set_style_align_items(Align::Center);
    root.set_style_width(100.0);
    root.set_style_height(80.0);

    let root_child0 = NodeRef::with_config(config.clone());
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::with_config(config.clone());
    root_child1.set_measure_fn(measure_90_10);
    root_child1.set_style_max_width_percent(50.0);
    root_child1.set_style_padding_percent(Edge::Top, 50.0);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(80.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(40.0, root_child0.layout_top());
    assert_float_eq!(0.0, root_child0.layout_width());
    assert_float_eq!(0.0, root_child0.layout_height());

    assert_float_eq!(50.0, root_child1.layout_left());
    assert_float_eq!(10.0, root_child1.layout_top());
    assert_float_eq!(50.0, root_child1.layout_width());
    assert_float_eq!(60.0, root_child1.layout_height());
}

#[test]
fn percent_margin_with_measure_func() {
    let config = yoga::config::new_config();

    let root = NodeRef::with_config(config.clone());
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(500.0);
    root.set_style_height(500.0);

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(100.0);
    root_child0.set_style_margin(Edge::Top, 0.0);
    root_child0.set_measure_fn(measure_100_100);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::with_config(config.clone());
    root_child1.set_style_width(100.0);
    root_child1.set_style_height(100.0);
    root_child1.set_style_margin(Edge::Top, 100.0);
    root_child1.set_measure_fn(measure_100_100);
    root.insert_child(&root_child1, 1);

    let root_child2 = NodeRef::with_config(config.clone());
    root_child2.set_style_width(100.0);
    root_child2.set_style_height(100.0);
    root_child2.set_style_margin_percent(Edge::Top, 10.0);
    root_child2.set_measure_fn(measure_100_100);
    root.insert_child(&root_child2, 2);

    let root_child3 = NodeRef::with_config(config.clone());
    root_child3.set_style_width(100.0);
    root_child3.set_style_height(100.0);
    root_child3.set_style_margin_percent(Edge::Top, 20.0);
    root_child3.set_measure_fn(measure_100_100);
    root.insert_child(&root_child3, 3);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(500.0, root.layout_width());
    assert_float_eq!(500.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(100.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child1.layout_left());
    assert_float_eq!(100.0, root_child1.layout_top());
    assert_float_eq!(100.0, root_child1.layout_width());
    assert_float_eq!(100.0, root_child1.layout_height());

    assert_float_eq!(200.0, root_child2.layout_left());
    assert_float_eq!(50.0, root_child2.layout_top());
    assert_float_eq!(100.0, root_child2.layout_width());
    assert_float_eq!(100.0, root_child2.layout_height());

    assert_float_eq!(300.0, root_child3.layout_left());
    assert_float_eq!(100.0, root_child3.layout_top());
    assert_float_eq!(100.0, root_child3.layout_width());
    assert_float_eq!(100.0, root_child3.layout_height());
}

#[test]
fn percent_padding_with_measure_func() {
    let config = yoga::config::new_config();

    let root = NodeRef::with_config(config.clone());
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::FlexStart);
    root.set_style_align_content(Align::FlexStart);
    root.set_style_width(500.0);
    root.set_style_height(500.0);

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(100.0);
    root_child0.set_style_padding(Edge::Top, 0.0);
    root_child0.set_measure_fn(measure_100_100);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::with_config(config.clone());
    root_child1.set_style_width(100.0);
    root_child1.set_style_height(100.0);
    root_child1.set_style_padding(Edge::Top, 100.0);
    root_child1.set_measure_fn(measure_100_100);
    root.insert_child(&root_child1, 1);

    let root_child2 = NodeRef::with_config(config.clone());
    root_child2.set_style_padding_percent(Edge::Top, 10.0);
    root_child2.set_measure_fn(measure_100_100);
    root.insert_child(&root_child2, 2);

    let root_child3 = NodeRef::with_config(config.clone());
    root_child3.set_style_padding_percent(Edge::Top, 20.0);
    root_child3.set_measure_fn(measure_100_100);
    root.insert_child(&root_child3, 3);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(500.0, root.layout_width());
    assert_float_eq!(500.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(100.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child1.layout_left());
    assert_float_eq!(0.0, root_child1.layout_top());
    assert_float_eq!(100.0, root_child1.layout_width());
    assert_float_eq!(100.0, root_child1.layout_height());

    assert_float_eq!(200.0, root_child2.layout_left());
    assert_float_eq!(0.0, root_child2.layout_top());
    assert_float_eq!(100.0, root_child2.layout_width());
    assert_float_eq!(150.0, root_child2.layout_height());

    assert_float_eq!(300.0, root_child3.layout_left());
    assert_float_eq!(0.0, root_child3.layout_top());
    assert_float_eq!(100.0, root_child3.layout_width());
    assert_float_eq!(200.0, root_child3.layout_height());
}

#[test]
fn percent_padding_and_percent_margin_with_measure_func() {
    let config = yoga::config::new_config();

    let root = NodeRef::with_config(config.clone());
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::FlexStart);
    root.set_style_align_content(Align::FlexStart);
    root.set_style_width(500.0);
    root.set_style_height(500.0);

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(100.0);
    root_child0.set_style_padding(Edge::Top, 0.0);
    root_child0.set_measure_fn(measure_100_100);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::with_config(config.clone());
    root_child1.set_style_width(100.0);
    root_child1.set_style_height(100.0);
    root_child1.set_style_padding(Edge::Top, 100.0);
    root_child1.set_measure_fn(measure_100_100);
    root.insert_child(&root_child1, 1);

    let root_child2 = NodeRef::with_config(config.clone());
    root_child2.set_style_padding_percent(Edge::Top, 10.0);
    root_child2.set_style_margin_percent(Edge::Top, 10.0);
    root_child2.set_measure_fn(measure_100_100);
    root.insert_child(&root_child2, 2);

    let root_child3 = NodeRef::with_config(config.clone());
    root_child3.set_style_padding_percent(Edge::Top, 20.0);
    root_child3.set_style_margin_percent(Edge::Top, 20.0);
    root_child3.set_measure_fn(measure_100_100);
    root.insert_child(&root_child3, 3);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(500.0, root.layout_width());
    assert_float_eq!(500.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(100.0, root_child0.layout_height());

    assert_float_eq!(100.0, root_child1.layout_left());
    assert_float_eq!(0.0, root_child1.layout_top());
    assert_float_eq!(100.0, root_child1.layout_width());
    assert_float_eq!(100.0, root_child1.layout_height());

    assert_float_eq!(200.0, root_child2.layout_left());
    assert_float_eq!(50.0, root_child2.layout_top());
    assert_float_eq!(100.0, root_child2.layout_width());
    assert_float_eq!(150.0, root_child2.layout_height());

    assert_float_eq!(300.0, root_child3.layout_left());
    assert_float_eq!(100.0, root_child3.layout_top());
    assert_float_eq!(100.0, root_child3.layout_width());
    assert_float_eq!(200.0, root_child3.layout_height());
}

#[test]
fn measure_content_box() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(200.0);
    root.set_style_box_sizing(BoxSizing::ContentBox);
    root.set_style_padding(Edge::All, 5.0);
    root.set_style_border(Edge::All, 10.0);

    let root_child0 = NodeRef::new();
    let measure_count = install_half_width_height(&root_child0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(1, measure_count.get());

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(130, root.layout_width());
    assert_float_eq!(230, root.layout_height());

    assert_float_eq!(15, root_child0.layout_left());
    assert_float_eq!(15, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(100, root_child0.layout_height());
}

#[test]
fn measure_border_box() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(200.0);
    root.set_style_box_sizing(BoxSizing::BorderBox);
    root.set_style_padding(Edge::All, 5.0);
    root.set_style_border(Edge::All, 10.0);

    let root_child0 = NodeRef::new();
    let measure_count = install_half_width_height(&root_child0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(1, measure_count.get());

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(15, root_child0.layout_left());
    assert_float_eq!(15, root_child0.layout_top());
    assert_float_eq!(70, root_child0.layout_width());
    assert_float_eq!(85, root_child0.layout_height());
}

#[test]
fn min_width_larger_than_width_propagates_to_auto_parent() {
    let root = NodeRef::new();

    let root_child0 = NodeRef::new();
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = NodeRef::new();
    root_child0_child0.set_style_width(50.0);
    root_child0_child0.set_style_min_width(100.0);
    root_child0_child0.set_style_height(50.0);
    root_child0.insert_child(&root_child0_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(100, root.layout_width());
    assert_float_eq!(50, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(100, root_child0.layout_width());
    assert_float_eq!(50, root_child0.layout_height());

    assert_float_eq!(0, root_child0_child0.layout_left());
    assert_float_eq!(0, root_child0_child0.layout_top());
    assert_float_eq!(100, root_child0_child0.layout_width());
    assert_float_eq!(50, root_child0_child0.layout_height());
}
