//! Mirrors `yoga/algorithm/PixelGrid.{h,cpp}` and `yoga/YGPixelGrid.{h,cpp}`.

use crate::enums::{Dimension, NodeType, PhysicalEdge};
use crate::node::NodeRef;

fn inexact_equals_d(a: f64, b: f64) -> bool {
    if !a.is_nan() && !b.is_nan() {
        (a - b).abs() < 0.0001
    } else {
        a.is_nan() && b.is_nan()
    }
}

/// Rounds a value to the pixel grid. Mirrors `YGRoundValueToPixelGrid`.
pub fn round_value_to_pixel_grid(
    value: f64,
    point_scale_factor: f64,
    force_ceil: bool,
    force_floor: bool,
) -> f32 {
    let mut scaled_value = value * point_scale_factor;
    // C `fmod` semantics: result has same sign as the dividend. To mirror the
    // upstream C++ post-correction of adding 1 to negative fractials, we use
    // the IEEE `%` operator and adjust.
    let raw = scaled_value % 1.0;
    let fractial = if raw < 0.0 { raw + 1.0 } else { raw };

    // NOTE: the apparent duplication between the `inexact_equals_d(fractial,
    // 1.0)` and `force_ceil` arms (both `scaled_value - fractial + 1.0`) is
    // intentional. They must remain separate `else if` arms because
    // `inexact_equals_d(fractial, 0.0)` (which sits between the explicit-1.0
    // arm and `force_floor`) has to win over `force_floor`, and likewise
    // `inexact_equals_d(fractial, 1.0)` has to win over `force_ceil`.
    // De-Morgan-ising into a single combined arm would change behavior for
    // `fractial ≈ 1.0 ∧ force_floor` (test:
    // `round_value_to_pixel_grid(5.999999, 2.0, false, true) == 6.0`).
    #[allow(clippy::if_same_then_else)]
    if inexact_equals_d(fractial, 0.0) {
        scaled_value -= fractial;
    } else if inexact_equals_d(fractial, 1.0) {
        scaled_value = scaled_value - fractial + 1.0;
    } else if force_ceil {
        scaled_value = scaled_value - fractial + 1.0;
    } else if force_floor {
        scaled_value -= fractial;
    } else {
        scaled_value = scaled_value - fractial
            + if !fractial.is_nan()
                && (fractial > 0.5 || inexact_equals_d(fractial, 0.5))
            {
                1.0
            } else {
                0.0
            };
    }

    if scaled_value.is_nan() || point_scale_factor.is_nan() {
        f32::NAN
    } else {
        (scaled_value / point_scale_factor) as f32
    }
}

pub fn round_layout_results_to_pixel_grid(node: &NodeRef, abs_left: f64, abs_top: f64) {
    let point_scale_factor = node.config().borrow().point_scale_factor() as f64;

    let node_left = node.borrow().layout.position(PhysicalEdge::Left) as f64;
    let node_top = node.borrow().layout.position(PhysicalEdge::Top) as f64;
    let node_width = node.borrow().layout.dimension(Dimension::Width) as f64;
    let node_height = node.borrow().layout.dimension(Dimension::Height) as f64;

    let abs_node_left = abs_left + node_left;
    let abs_node_top = abs_top + node_top;
    let abs_node_right = abs_node_left + node_width;
    let abs_node_bottom = abs_node_top + node_height;

    if point_scale_factor != 0.0 {
        let text_rounding = node.node_type() == NodeType::Text;
        node.borrow_mut().layout.set_position(
            PhysicalEdge::Left,
            round_value_to_pixel_grid(node_left, point_scale_factor, false, text_rounding),
        );
        node.borrow_mut().layout.set_position(
            PhysicalEdge::Top,
            round_value_to_pixel_grid(node_top, point_scale_factor, false, text_rounding),
        );

        let scaled_w = node_width * point_scale_factor;
        let has_fractional_width = !inexact_equals_d(scaled_w.round(), scaled_w);
        let scaled_h = node_height * point_scale_factor;
        let has_fractional_height = !inexact_equals_d(scaled_h.round(), scaled_h);

        let new_w = round_value_to_pixel_grid(
            abs_node_right,
            point_scale_factor,
            text_rounding && has_fractional_width,
            text_rounding && !has_fractional_width,
        ) - round_value_to_pixel_grid(abs_node_left, point_scale_factor, false, text_rounding);

        let new_h = round_value_to_pixel_grid(
            abs_node_bottom,
            point_scale_factor,
            text_rounding && has_fractional_height,
            text_rounding && !has_fractional_height,
        ) - round_value_to_pixel_grid(abs_node_top, point_scale_factor, false, text_rounding);

        node.borrow_mut().layout.set_dimension(Dimension::Width, new_w);
        node.borrow_mut().layout.set_dimension(Dimension::Height, new_h);
    }

    let children = node.children();
    for child in children {
        round_layout_results_to_pixel_grid(&child, abs_node_left, abs_node_top);
    }
}
