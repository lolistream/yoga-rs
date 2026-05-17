//! Ported from `tests/YGAspectRatioTest.cpp` (upstream).

#[macro_use]
mod common;

use yoga::{
    Align, Direction, Edge, FlexDirection, Justify, MeasureMode, NodeRef, PositionType, Size,
    YG_UNDEFINED,
};

fn measure(
    _n: &NodeRef,
    width: f32,
    width_mode: MeasureMode,
    height: f32,
    height_mode: MeasureMode,
) -> Size {
    Size {
        width: if width_mode == MeasureMode::Exactly { width } else { 50.0 },
        height: if height_mode == MeasureMode::Exactly { height } else { 50.0 },
    }
}

#[test]
fn aspect_ratio_cross_defined() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_width(50.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(50.0, root_child0.layout_width());
    assert_eq!(50.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_main_defined() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_height(50.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(50.0, root_child0.layout_width());
    assert_eq!(50.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_both_dimensions_defined_row() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(50.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(100.0, root_child0.layout_width());
    assert_eq!(100.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_both_dimensions_defined_column() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(50.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(50.0, root_child0.layout_width());
    assert_eq!(50.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_align_stretch() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(100.0, root_child0.layout_width());
    assert_eq!(100.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_flex_grow() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_height(50.0);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(100.0, root_child0.layout_width());
    assert_eq!(100.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_flex_shrink() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_height(150.0);
    root_child0.set_style_flex_shrink(1.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(100.0, root_child0.layout_width());
    assert_eq!(100.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_flex_shrink_2() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_height_percent(100.0);
    root_child0.set_style_flex_shrink(1.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::new();
    root_child1.set_style_height_percent(100.0);
    root_child1.set_style_flex_shrink(1.0);
    root_child1.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(50.0, root_child0.layout_width());
    assert_eq!(50.0, root_child0.layout_height());

    assert_eq!(0.0, root_child1.layout_left());
    assert_eq!(50.0, root_child1.layout_top());
    assert_eq!(50.0, root_child1.layout_width());
    assert_eq!(50.0, root_child1.layout_height());
}

#[test]
fn aspect_ratio_basis() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_flex_basis(50.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(50.0, root_child0.layout_width());
    assert_eq!(50.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_absolute_layout_width_defined() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_position(Edge::Left, 0.0);
    root_child0.set_style_position(Edge::Top, 0.0);
    root_child0.set_style_width(50.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(50.0, root_child0.layout_width());
    assert_eq!(50.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_absolute_layout_height_defined() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_position(Edge::Left, 0.0);
    root_child0.set_style_position(Edge::Top, 0.0);
    root_child0.set_style_height(50.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(50.0, root_child0.layout_width());
    assert_eq!(50.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_with_max_cross_defined() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_height(50.0);
    root_child0.set_style_max_width(40.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(40.0, root_child0.layout_width());
    assert_eq!(50.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_with_max_main_defined() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_width(50.0);
    root_child0.set_style_max_height(40.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(40.0, root_child0.layout_width());
    assert_eq!(40.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_with_min_cross_defined() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_height(30.0);
    root_child0.set_style_min_width(40.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(40.0, root_child0.layout_width());
    assert_eq!(30.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_with_min_main_defined() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_width(30.0);
    root_child0.set_style_min_height(40.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(40.0, root_child0.layout_width());
    assert_eq!(40.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_double_cross() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_height(50.0);
    root_child0.set_style_aspect_ratio(2.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(100.0, root_child0.layout_width());
    assert_eq!(50.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_half_cross() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_height(100.0);
    root_child0.set_style_aspect_ratio(0.5);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(50.0, root_child0.layout_width());
    assert_eq!(100.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_double_main() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_width(50.0);
    root_child0.set_style_aspect_ratio(0.5);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(50.0, root_child0.layout_width());
    assert_eq!(100.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_half_main() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_width(100.0);
    root_child0.set_style_aspect_ratio(2.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(100.0, root_child0.layout_width());
    assert_eq!(50.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_with_measure_func() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_measure_fn(measure);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(50.0, root_child0.layout_width());
    assert_eq!(50.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_width_height_flex_grow_row() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(200.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(100.0, root_child0.layout_width());
    assert_eq!(100.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_width_height_flex_grow_column() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(200.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(100.0, root_child0.layout_width());
    assert_eq!(100.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_height_as_flex_basis() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(200.0);
    root.set_style_height(200.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_height(50.0);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::new();
    root_child1.set_style_height(100.0);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(75.0, root_child0.layout_width());
    assert_eq!(75.0, root_child0.layout_height());

    assert_eq!(75.0, root_child1.layout_left());
    assert_eq!(0.0, root_child1.layout_top());
    assert_eq!(125.0, root_child1.layout_width());
    assert_eq!(125.0, root_child1.layout_height());
}

#[test]
fn aspect_ratio_width_as_flex_basis() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(200.0);
    root.set_style_height(200.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_width(50.0);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::new();
    root_child1.set_style_width(100.0);
    root_child1.set_style_flex_grow(1.0);
    root_child1.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(75.0, root_child0.layout_width());
    assert_eq!(75.0, root_child0.layout_height());

    assert_eq!(0.0, root_child1.layout_left());
    assert_eq!(75.0, root_child1.layout_top());
    assert_eq!(125.0, root_child1.layout_width());
    assert_eq!(125.0, root_child1.layout_height());
}

#[test]
fn aspect_ratio_overrides_flex_grow_row() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_width(50.0);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_aspect_ratio(0.5);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(100.0, root_child0.layout_width());
    assert_eq!(200.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_overrides_flex_grow_column() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_height(50.0);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_aspect_ratio(2.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(200.0, root_child0.layout_width());
    assert_eq!(100.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_left_right_absolute() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_position(Edge::Left, 10.0);
    root_child0.set_style_position(Edge::Top, 10.0);
    root_child0.set_style_position(Edge::Right, 10.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(10.0, root_child0.layout_left());
    assert_eq!(10.0, root_child0.layout_top());
    assert_eq!(80.0, root_child0.layout_width());
    assert_eq!(80.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_top_bottom_absolute() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_position_type(PositionType::Absolute);
    root_child0.set_style_position(Edge::Left, 10.0);
    root_child0.set_style_position(Edge::Top, 10.0);
    root_child0.set_style_position(Edge::Bottom, 10.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(10.0, root_child0.layout_left());
    assert_eq!(10.0, root_child0.layout_top());
    assert_eq!(80.0, root_child0.layout_width());
    assert_eq!(80.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_width_overrides_align_stretch_row() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_width(50.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(50.0, root_child0.layout_width());
    assert_eq!(50.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_height_overrides_align_stretch_column() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_height(50.0);
    root_child0.set_style_aspect_ratio(1.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(50.0, root_child0.layout_width());
    assert_eq!(50.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_allow_child_overflow_parent_size() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_height(50.0);
    root_child0.set_style_aspect_ratio(4.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(100.0, root.layout_width());
    assert_eq!(50.0, root.layout_height());

    assert_eq!(200.0, root_child0.layout_width());
    assert_eq!(50.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_defined_main_with_margin() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::Center);
    root.set_style_justify_content(Justify::Center);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_height(50.0);
    root_child0.set_style_aspect_ratio(1.0);
    root_child0.set_style_margin(Edge::Left, 10.0);
    root_child0.set_style_margin(Edge::Right, 10.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(100.0, root.layout_width());
    assert_eq!(100.0, root.layout_height());

    assert_eq!(50.0, root_child0.layout_width());
    assert_eq!(50.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_defined_cross_with_margin() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::Center);
    root.set_style_justify_content(Justify::Center);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_width(50.0);
    root_child0.set_style_aspect_ratio(1.0);
    root_child0.set_style_margin(Edge::Left, 10.0);
    root_child0.set_style_margin(Edge::Right, 10.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(100.0, root.layout_width());
    assert_eq!(100.0, root.layout_height());

    assert_eq!(50.0, root_child0.layout_width());
    assert_eq!(50.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_defined_cross_with_main_margin() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::Center);
    root.set_style_justify_content(Justify::Center);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_width(50.0);
    root_child0.set_style_aspect_ratio(1.0);
    root_child0.set_style_margin(Edge::Top, 10.0);
    root_child0.set_style_margin(Edge::Bottom, 10.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(100.0, root.layout_width());
    assert_eq!(100.0, root.layout_height());

    assert_eq!(50.0, root_child0.layout_width());
    assert_eq!(50.0, root_child0.layout_height());
}

#[test]
fn aspect_ratio_should_prefer_explicit_height() {
    let config = yoga::config::new_config();
    config.borrow_mut().set_use_web_defaults(true);

    let root = NodeRef::with_config(config.clone());
    root.set_style_flex_direction(FlexDirection::Column);

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_style_flex_direction(FlexDirection::Column);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = NodeRef::with_config(config.clone());
    root_child0_child0.set_style_flex_direction(FlexDirection::Column);
    root_child0_child0.set_style_height(100.0);
    root_child0_child0.set_style_aspect_ratio(2.0);
    root_child0.insert_child(&root_child0_child0, 0);

    root.calculate_layout(100.0, 200.0, Direction::LTR);

    assert_eq!(100.0, root.layout_width());
    assert_eq!(200.0, root.layout_height());

    assert_eq!(100.0, root_child0.layout_width());
    assert_eq!(100.0, root_child0.layout_height());

    assert_eq!(200.0, root_child0_child0.layout_width());
    assert_eq!(100.0, root_child0_child0.layout_height());
}

#[test]
fn aspect_ratio_should_prefer_explicit_width() {
    let config = yoga::config::new_config();
    config.borrow_mut().set_use_web_defaults(true);

    let root = NodeRef::with_config(config.clone());
    root.set_style_flex_direction(FlexDirection::Row);

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_style_flex_direction(FlexDirection::Row);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = NodeRef::with_config(config.clone());
    root_child0_child0.set_style_flex_direction(FlexDirection::Row);
    root_child0_child0.set_style_width(100.0);
    root_child0_child0.set_style_aspect_ratio(0.5);
    root_child0.insert_child(&root_child0_child0, 0);

    root.calculate_layout(200.0, 100.0, Direction::LTR);

    assert_eq!(200.0, root.layout_width());
    assert_eq!(100.0, root.layout_height());

    assert_eq!(100.0, root_child0.layout_width());
    assert_eq!(100.0, root_child0.layout_height());

    assert_eq!(100.0, root_child0_child0.layout_width());
    assert_eq!(200.0, root_child0_child0.layout_height());
}

#[test]
fn aspect_ratio_should_prefer_flexed_dimension() {
    let config = yoga::config::new_config();
    config.borrow_mut().set_use_web_defaults(true);

    let root = NodeRef::with_config(config.clone());

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_style_flex_direction(FlexDirection::Column);
    root_child0.set_style_aspect_ratio(2.0);
    root_child0.set_style_flex_grow(1.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = NodeRef::with_config(config.clone());
    root_child0_child0.set_style_aspect_ratio(4.0);
    root_child0_child0.set_style_flex_grow(1.0);
    root_child0.insert_child(&root_child0_child0, 0);

    root.calculate_layout(100.0, 100.0, Direction::LTR);

    assert_eq!(100.0, root.layout_width());
    assert_eq!(100.0, root.layout_height());

    assert_eq!(100.0, root_child0.layout_width());
    assert_eq!(50.0, root_child0.layout_height());

    assert_eq!(200.0, root_child0_child0.layout_width());
    assert_eq!(50.0, root_child0_child0.layout_height());
}
