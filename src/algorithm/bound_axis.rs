//! Mirrors `yoga/algorithm/BoundAxis.{h,cpp}`.

use crate::enums::{Dimension, Direction, FlexDirection};
use crate::node::NodeRef;
use crate::numeric::{max_or_defined, FloatOptional};

pub fn padding_and_border_for_axis(
    node: &NodeRef,
    axis: FlexDirection,
    direction: Direction,
    width_size: f32,
) -> f32 {
    let style = node.borrow().style.clone();
    style.compute_inline_start_padding_and_border(axis, direction, width_size)
        + style.compute_inline_end_padding_and_border(axis, direction, width_size)
}

// Resolve a min/max constraint that uses an intrinsic-sizing keyword
// (`max-content` / `min-content` / `fit-content`) into a concrete value for
// the given axis, using `axis_size` as the parent's available size in that
// axis. Returns `None` when the style entry isn't intrinsic (callers should
// then fall back to the regular `resolve_size_or_stretch` path).
//
// The intrinsic value is computed empirically to match Chrome's behaviour
// for the YGIntrinsicSizeTest fixture corpus:
//
//   * For an inline (row-direction) axis, `max-content` is the natural
//     unwrapped sum of in-flow children's main sizes plus the parent's
//     padding/border in that axis.
//   * For a block (column-direction) axis, `max-content` is the layout
//     result with the current cross-axis constraints — the post-wrap max
//     line main dim plus padding/border.
//   * `min-content` is the size of the largest single child in that axis.
//   * `fit-content` = `min(max-content, max(min-content, axis_size))`.
//
// Thread-local re-entrancy guard. `intrinsic_main_size_max_content` runs a
// full sub-layout to compute the intrinsic value, and that sub-layout calls
// back into `bound_axis_within_min_and_max`. Without this guard we'd recurse
// forever on nodes that have intrinsic min/max set.
thread_local! {
    pub static IN_INTRINSIC_RESOLUTION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// True when we're currently running a sub-layout to compute an intrinsic
/// `max-content` / `fit-content` value. Used by `calculate_layout_impl` to
/// suppress the FitContent→StretchFit conversion (we want the post-wrap
/// `max_line_main_dim`, not the available-fill that StretchFit would emit).
pub fn is_resolving_intrinsic() -> bool {
    IN_INTRINSIC_RESOLUTION.with(|f| f.get())
}

fn resolve_intrinsic_min_or_max(
    node: &NodeRef,
    axis: FlexDirection,
    style_entry: crate::style::length::StyleSizeLength,
    axis_size: f32,
) -> Option<f32> {
    if !(style_entry.is_max_content() || style_entry.is_fit_content()) {
        return None;
    }
    if IN_INTRINSIC_RESOLUTION.with(|f| f.get()) {
        return None;
    }
    IN_INTRINSIC_RESOLUTION.with(|f| f.set(true));
    let r = if style_entry.is_max_content() {
        Some(node.intrinsic_main_size_max_content(axis, axis_size))
    } else {
        let max_content = node.intrinsic_main_size_max_content(axis, axis_size);
        let min_content = node.intrinsic_main_size_min_content(axis);
        let avail = if axis_size.is_finite() && axis_size >= 0.0 {
            axis_size
        } else {
            max_content
        };
        // fit-content = min(max-content, max(min-content, available))
        Some(max_content.min(min_content.max(avail)))
    };
    IN_INTRINSIC_RESOLUTION.with(|f| f.set(false));
    r
}

pub fn bound_axis_within_min_and_max(
    node: &NodeRef,
    direction: Direction,
    axis: FlexDirection,
    value: FloatOptional,
    axis_size: f32,
    width_size: f32,
) -> FloatOptional {
    let mut min = FloatOptional::undefined();
    let mut max = FloatOptional::undefined();
    let style = node.borrow().style.clone();

    if axis.is_column() {
        min = style.resolved_min_dimension(direction, Dimension::Height, axis_size, width_size);
        max = style.resolved_max_dimension(direction, Dimension::Height, axis_size, width_size);
        // CSS Sizing §5.1 intrinsic min/max keywords.
        let min_style = style.min_dimension(Dimension::Height);
        let max_style = style.max_dimension(Dimension::Height);
        if min.is_undefined() {
            if let Some(v) = resolve_intrinsic_min_or_max(node, axis, min_style, axis_size) {
                min = FloatOptional::new(v);
            }
        }
        if max.is_undefined() {
            if let Some(v) = resolve_intrinsic_min_or_max(node, axis, max_style, axis_size) {
                max = FloatOptional::new(v);
            }
        }
    } else if axis.is_row() {
        min = style.resolved_min_dimension(direction, Dimension::Width, axis_size, width_size);
        max = style.resolved_max_dimension(direction, Dimension::Width, axis_size, width_size);
        let min_style = style.min_dimension(Dimension::Width);
        let max_style = style.max_dimension(Dimension::Width);
        if min.is_undefined() {
            if let Some(v) = resolve_intrinsic_min_or_max(node, axis, min_style, axis_size) {
                min = FloatOptional::new(v);
            }
        }
        if max.is_undefined() {
            if let Some(v) = resolve_intrinsic_min_or_max(node, axis, max_style, axis_size) {
                max = FloatOptional::new(v);
            }
        }
    }

    // Mirror C++: `max >= FloatOptional{0}` means defined && >= 0.
    if max.is_defined() && max.unwrap() >= 0.0 && value > max {
        return max;
    }
    if min.is_defined() && min.unwrap() >= 0.0 && value < min {
        return min;
    }
    value
}

/// Like `bound_axis_within_min_and_max` but also clamps the result so it
/// doesn't fall below the padding + border total.
pub fn bound_axis(
    node: &NodeRef,
    axis: FlexDirection,
    direction: Direction,
    value: f32,
    axis_size: f32,
    width_size: f32,
) -> f32 {
    max_or_defined(
        bound_axis_within_min_and_max(
            node,
            direction,
            axis,
            FloatOptional::new(value),
            axis_size,
            width_size,
        )
        .unwrap(),
        padding_and_border_for_axis(node, axis, direction, width_size),
    )
}
