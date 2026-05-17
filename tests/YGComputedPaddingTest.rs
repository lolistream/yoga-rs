//! Ported from `tests/YGComputedPaddingTest.cpp`.

#[macro_use]
mod common;

use yoga::{Direction, Edge, NodeRef};

#[test]
fn computed_layout_padding() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_padding_percent(Edge::Start, 10.0);

    root.calculate_layout(100.0, 100.0, Direction::LTR);
    assert_float_eq!(10, root.layout_padding(Edge::Left));
    assert_float_eq!(0, root.layout_padding(Edge::Right));

    root.calculate_layout(100.0, 100.0, Direction::RTL);
    assert_float_eq!(0, root.layout_padding(Edge::Left));
    assert_float_eq!(10, root.layout_padding(Edge::Right));
}

#[test]
fn padding_side_overrides_horizontal_and_vertical() {
    let edges = [Edge::Top, Edge::Bottom, Edge::Start, Edge::End, Edge::Left, Edge::Right];
    for edge_value in [0_i32, 1_i32] {
        for edge in edges.iter().copied() {
            let horizontal_or_vertical = if edge == Edge::Top || edge == Edge::Bottom { Edge::Vertical } else { Edge::Horizontal };
            let root = NodeRef::new();
            root.set_style_width(100.0);
            root.set_style_height(100.0);
            root.set_style_padding(horizontal_or_vertical, 10.0);
            root.set_style_padding(edge, edge_value as f32);

            root.calculate_layout(100.0, 100.0, Direction::LTR);
            assert_float_eq!(edge_value as f32, root.layout_padding(edge));
        }
    }
}

#[test]
fn padding_side_overrides_all() {
    let edges = [Edge::Top, Edge::Bottom, Edge::Start, Edge::End, Edge::Left, Edge::Right];
    for edge_value in [0_i32, 1_i32] {
        for edge in edges.iter().copied() {
            let root = NodeRef::new();
            root.set_style_width(100.0);
            root.set_style_height(100.0);
            root.set_style_padding(Edge::All, 10.0);
            root.set_style_padding(edge, edge_value as f32);
            root.calculate_layout(100.0, 100.0, Direction::LTR);
            assert_float_eq!(edge_value as f32, root.layout_padding(edge));
        }
    }
}

#[test]
fn padding_horizontal_and_vertical_overrides_all() {
    let directions = [Edge::Horizontal, Edge::Vertical];
    for direction_value in [0_i32, 1_i32] {
        for direction in directions.iter().copied() {
            let root = NodeRef::new();
            root.set_style_width(100.0);
            root.set_style_height(100.0);
            root.set_style_padding(Edge::All, 10.0);
            root.set_style_padding(direction, direction_value as f32);

            root.calculate_layout(100.0, 100.0, Direction::LTR);
            if direction == Edge::Vertical {
                assert_float_eq!(direction_value as f32, root.layout_padding(Edge::Top));
                assert_float_eq!(direction_value as f32, root.layout_padding(Edge::Bottom));
            } else {
                assert_float_eq!(direction_value as f32, root.layout_padding(Edge::Start));
                assert_float_eq!(direction_value as f32, root.layout_padding(Edge::End));
                assert_float_eq!(direction_value as f32, root.layout_padding(Edge::Left));
                assert_float_eq!(direction_value as f32, root.layout_padding(Edge::Right));
            }
        }
    }
}
