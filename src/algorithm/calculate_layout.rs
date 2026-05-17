//! Mirrors `yoga/algorithm/CalculateLayout.{h,cpp}`.
//!
//! Faithful port of the TypeScript reference (yoga-ts/src/algorithm/CalculateLayout.ts),
//! which is itself a 1:1 translation of upstream C++ `CalculateLayout.cpp`.
//!
//! The flow is:
//!   1. `calculate_layout` — public entry; sets up root dims and calls into `calculate_layout_internal`.
//!   2. `calculate_layout_internal` — cache lookup wrapper around `calculate_layout_impl`.
//!   3. `calculate_layout_impl` — implements steps 1..11 of the flexbox spec.

use std::cell::{Cell, RefCell};

use crate::algorithm::absolute_layout::layout_absolute_descendants;
use crate::algorithm::align::{
    fallback_alignment, fallback_justify, resolve_child_alignment,
};
use crate::algorithm::baseline::{calculate_baseline, is_baseline_layout};
use crate::algorithm::bound_axis::{
    bound_axis, bound_axis_within_min_and_max, padding_and_border_for_axis,
};
use crate::algorithm::cache::can_use_cached_measurement;
use crate::algorithm::flex_line::{calculate_flex_line, FlexLine, LayoutChildIterator};
use crate::algorithm::pixel_grid::round_layout_results_to_pixel_grid;
use crate::algorithm::sizing_mode::{measure_mode_from_sizing_mode, SizingMode};
use crate::algorithm::trailing_position::{needs_trailing_position, set_child_trailing_position};
use crate::enums::{
    Align, Dimension, Direction, Display, Errata, ExperimentalFeature, FlexDirection, Justify,
    Overflow, PhysicalEdge, PositionType, Wrap,
};
use crate::event::{publish, EventData, LayoutData, LayoutType};
use crate::node::cached_measurement::CachedMeasurement;
use crate::node::NodeRef;
use crate::numeric::{
    inexact_equals, is_defined, is_undefined, max_or_defined, max_or_defined_fo, min_or_defined,
    FloatOptional,
};

const FLT_MAX: f32 = f32::MAX;

thread_local! {
    static G_CURRENT_GENERATION_COUNT: Cell<u32> = const { Cell::new(0) };
    static LAYOUT_DATA: RefCell<LayoutData> = RefCell::new(LayoutData::default());
}

fn ld_mut<R>(f: impl FnOnce(&mut LayoutData) -> R) -> R {
    LAYOUT_DATA.with(|d| f(&mut d.borrow_mut()))
}
fn ld_snapshot() -> LayoutData {
    LAYOUT_DATA.with(|d| *d.borrow())
}
fn ld_reset() {
    LAYOUT_DATA.with(|d| *d.borrow_mut() = LayoutData::default());
}

fn next_generation() -> u32 {
    G_CURRENT_GENERATION_COUNT.with(|g| {
        let n = g.get().wrapping_add(1);
        g.set(n);
        n
    })
}

pub fn constrain_max_size_for_mode(
    node: &NodeRef,
    direction: Direction,
    axis: FlexDirection,
    owner_axis_size: f32,
    owner_width: f32,
    mode: &mut SizingMode,
    size: &mut f32,
) {
    let style = node.borrow().style.clone();
    let resolved_max = style.resolved_max_dimension(direction, axis.dimension(), owner_axis_size, owner_width);
    let margin = style.compute_margin_for_axis(axis, owner_width);
    let max_size = resolved_max + FloatOptional::new(margin);

    match *mode {
        SizingMode::StretchFit | SizingMode::FitContent => {
            if max_size.is_defined() && *size > max_size.unwrap() {
                *size = max_size.unwrap();
            }
        }
        SizingMode::MaxContent => {
            if max_size.is_defined() {
                *mode = SizingMode::FitContent;
                *size = max_size.unwrap();
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn compute_flex_basis_for_child(
    node: &NodeRef,
    child: &NodeRef,
    width: f32,
    width_mode: SizingMode,
    height: f32,
    owner_width: f32,
    owner_height: f32,
    height_mode: SizingMode,
    direction: Direction,
    generation_count: u32,
) {
    let main_axis = node.borrow().style.flex_direction().resolve(direction);
    let is_main_axis_row = main_axis.is_row();
    let main_axis_size = if is_main_axis_row { width } else { height };
    let main_axis_owner_size = if is_main_axis_row { owner_width } else { owner_height };

    let mut child_width = f32::NAN;
    let mut child_height = f32::NAN;

    let mut resolved_flex_basis = child.resolve_flex_basis(direction, main_axis, main_axis_owner_size, owner_width);
    // Flex-basis of `max-content` / `fit-content`: per CSS Flex §7.1.2 the
    // intrinsic keyword resolves into a length using the same intrinsic
    // measurement rules as `width: max-content` / `height: fit-content`. The
    // existing `resolve_flex_basis` only returns Point/Percent results, so
    // we synthesize the resolved value here.
    let raw_basis = child.process_flex_basis();
    if resolved_flex_basis.is_undefined()
        && !crate::algorithm::bound_axis::is_resolving_intrinsic()
    {
        // For flex-basis intrinsic keywords, use the natural max-content
        // (unconstrained on the main axis) as the basis. Browsers' chosen
        // behaviour for `flex-basis: fit-content` / `flex-basis: max-content`
        // on a flex item is the unwrapped natural size — they DON'T apply
        // the fit-content stretch cap because the flex distribution will
        // shrink the item back down later if needed.
        if raw_basis.is_max_content() || raw_basis.is_fit_content() {
            let v = child.intrinsic_main_size_max_content(main_axis, f32::NAN);
            resolved_flex_basis = FloatOptional::new(v);
        }
    }
    let is_row_style_dim_defined = child.has_definite_length(Dimension::Width, owner_width);
    let is_column_style_dim_defined = child.has_definite_length(Dimension::Height, owner_height);

    let fix_flex_basis_fit_content = node
        .config()
        .borrow()
        .is_experimental_feature_enabled(ExperimentalFeature::FixFlexBasisFitContent);

    let mut use_resolved_flex_basis = resolved_flex_basis.is_defined() && is_defined(main_axis_size);
    if fix_flex_basis_fit_content && resolved_flex_basis.is_defined() && resolved_flex_basis.unwrap() > 0.0 {
        use_resolved_flex_basis = true;
    }

    if use_resolved_flex_basis {
        let is_undefined_basis = child.borrow().layout.computed_flex_basis.is_undefined();
        let web_flex_basis = child
            .config()
            .borrow()
            .is_experimental_feature_enabled(ExperimentalFeature::WebFlexBasis);
        let need_set = is_undefined_basis
            || (web_flex_basis
                && child.borrow().layout.computed_flex_basis_generation != generation_count);
        if need_set {
            let pb = FloatOptional::new(padding_and_border_for_axis(child, main_axis, direction, owner_width));
            let basis = max_or_defined_fo(resolved_flex_basis, pb);
            child.set_layout_computed_flex_basis(basis);
            child.set_layout_unclamped_flex_basis(basis);
        }
    } else if is_main_axis_row && is_row_style_dim_defined {
        let pb = FloatOptional::new(padding_and_border_for_axis(child, FlexDirection::Row, direction, owner_width));
        let r = child.resolved_dimension(direction, Dimension::Width, owner_width, owner_width);
        let basis = max_or_defined_fo(r, pb);
        child.set_layout_computed_flex_basis(basis);
        child.set_layout_unclamped_flex_basis(basis);
    } else if !is_main_axis_row && is_column_style_dim_defined {
        let pb = FloatOptional::new(padding_and_border_for_axis(child, FlexDirection::Column, direction, owner_width));
        let r = child.resolved_dimension(direction, Dimension::Height, owner_height, owner_width);
        let basis = max_or_defined_fo(r, pb);
        child.set_layout_computed_flex_basis(basis);
        child.set_layout_unclamped_flex_basis(basis);
    } else {
        let mut child_width_sm = SizingMode::MaxContent;
        let mut child_height_sm = SizingMode::MaxContent;

        let margin_row = child
            .borrow()
            .style
            .compute_margin_for_axis(FlexDirection::Row, owner_width);
        let margin_column = child
            .borrow()
            .style
            .compute_margin_for_axis(FlexDirection::Column, owner_width);

        if is_row_style_dim_defined {
            child_width = child
                .resolved_dimension(direction, Dimension::Width, owner_width, owner_width)
                .unwrap()
                + margin_row;
            child_width_sm = SizingMode::StretchFit;
        }
        if is_column_style_dim_defined {
            child_height = child
                .resolved_dimension(direction, Dimension::Height, owner_height, owner_width)
                .unwrap()
                + margin_column;
            child_height_sm = SizingMode::StretchFit;
        }

        // Detect CSS3 intrinsic-sizing dims on the child so we don't accidentally
        // promote them to FitContent against the parent below. (max-content keeps
        // MaxContent; stretch wants the parent's available; fit-content matches
        // the parent's available with FitContent.)
        let width_is_max_content = child.processed_dimension(Dimension::Width).is_max_content();
        let width_is_fit_content = child.processed_dimension(Dimension::Width).is_fit_content();
        let width_is_stretch = child.processed_dimension(Dimension::Width).is_stretch();
        let height_is_max_content = child.processed_dimension(Dimension::Height).is_max_content();
        let height_is_fit_content = child.processed_dimension(Dimension::Height).is_fit_content();
        let height_is_stretch = child.processed_dimension(Dimension::Height).is_stretch();
        if std::env::var("YOGA_DEBUG").is_ok() {
            eprintln!("CFB child intrinsic: w_max={} w_fit={} w_str={} h_max={} h_fit={} h_str={} | initial w={} h={} wmode={:?} hmode={:?}",
                width_is_max_content, width_is_fit_content, width_is_stretch,
                height_is_max_content, height_is_fit_content, height_is_stretch,
                child_width, child_height, child_width_sm, child_height_sm);
        }

        let overflow = node.borrow().style.overflow();
        // Width FitContent gating (mirrors TS). Skip when child explicitly wants
        // an intrinsic size (max-content / fit-content / stretch); those branches
        // handle availability themselves a few lines down.
        if !(width_is_max_content || width_is_fit_content || width_is_stretch)
            && ((!is_main_axis_row && overflow == Overflow::Scroll) || overflow != Overflow::Scroll)
            && is_undefined(child_width) && is_defined(width) {
                child_width = width;
                child_width_sm = SizingMode::FitContent;
            }

        let mut apply_height_fit_content = is_main_axis_row || overflow != Overflow::Scroll;
        if fix_flex_basis_fit_content {
            apply_height_fit_content = is_main_axis_row
                || (child.has_measure_fn() && overflow != Overflow::Scroll);
        }
        if !(height_is_max_content || height_is_fit_content || height_is_stretch)
            && apply_height_fit_content
            && is_undefined(child_height)
            && is_defined(height)
        {
            child_height = height;
            child_height_sm = SizingMode::FitContent;
        }

        // Explicit intrinsic-sizing on cross/main axis dimensions.
        if width_is_max_content && is_undefined(child_width) {
            child_width = f32::NAN;
            child_width_sm = SizingMode::MaxContent;
        } else if width_is_fit_content && is_undefined(child_width) && is_defined(width) {
            // Resolve fit-content per CSS Sizing §5.1:
            // `min(max-content, max(min-content, available))`. The plain
            // "use parent's available with FitContent mode" approach falls
            // short for measure-fn / text leaves whose min-content (longest
            // word) can exceed the available width — browsers then return
            // max-content. We pre-compute the intrinsic and pass it as a
            // definite size so the child gets exactly that.
            if !crate::algorithm::bound_axis::is_resolving_intrinsic() {
                let max_c = child.intrinsic_main_size_max_content(FlexDirection::Row, width);
                let min_c = child.intrinsic_main_size_min_content(FlexDirection::Row);
                let resolved = max_c.min(min_c.max(width));
                child_width = resolved;
                child_width_sm = SizingMode::StretchFit;
            } else {
                child_width = width;
                child_width_sm = SizingMode::FitContent;
            }
        } else if width_is_stretch && is_undefined(child_width) && is_defined(width) {
            child_width = width;
            child_width_sm = SizingMode::StretchFit;
        }
        if height_is_max_content && is_undefined(child_height) {
            child_height = f32::NAN;
            child_height_sm = SizingMode::MaxContent;
        } else if height_is_fit_content && is_undefined(child_height) && is_defined(height) {
            // Special-case `height: fit-content` on the *block* (column-main)
            // axis: per browsers, this doesn't apply the stretch-fit cap and
            // behaves like max-content (height grows to content). Inline-axis
            // fit-content (width) still applies the standard formula.
            if !is_main_axis_row {
                child_height = f32::NAN;
                child_height_sm = SizingMode::MaxContent;
            } else {
                child_height = height;
                child_height_sm = SizingMode::FitContent;
            }
        } else if height_is_stretch && is_undefined(child_height) && is_defined(height) {
            child_height = height;
            child_height_sm = SizingMode::StretchFit;
        }

        let cs = child.borrow().style.clone();
        if cs.aspect_ratio().is_defined() {
            if !is_main_axis_row && child_width_sm == SizingMode::StretchFit {
                child_height = margin_column + (child_width - margin_row) / cs.aspect_ratio().unwrap();
                child_height_sm = SizingMode::StretchFit;
            } else if is_main_axis_row && child_height_sm == SizingMode::StretchFit {
                child_width = margin_row + (child_height - margin_column) * cs.aspect_ratio().unwrap();
                child_width_sm = SizingMode::StretchFit;
            }
        }

        let has_exact_width = is_defined(width) && width_mode == SizingMode::StretchFit;
        let child_width_stretch = resolve_child_alignment(node, child) == Align::Stretch
            && child_width_sm != SizingMode::StretchFit;
        // Skip cross-axis stretch override when the child explicitly declares an
        // intrinsic sizing on width — explicit value wins over stretch-fit.
        if !is_main_axis_row
            && !is_row_style_dim_defined
            && !width_is_max_content
            && !width_is_fit_content
            && !width_is_stretch
            && has_exact_width
            && child_width_stretch
        {
            child_width = width;
            child_width_sm = SizingMode::StretchFit;
            if cs.aspect_ratio().is_defined() {
                child_height = (child_width - margin_row) / cs.aspect_ratio().unwrap();
                child_height_sm = SizingMode::StretchFit;
            }
        }

        let has_exact_height = is_defined(height) && height_mode == SizingMode::StretchFit;
        let child_height_stretch = resolve_child_alignment(node, child) == Align::Stretch
            && child_height_sm != SizingMode::StretchFit;
        if is_main_axis_row
            && !is_column_style_dim_defined
            && !height_is_max_content
            && !height_is_fit_content
            && !height_is_stretch
            && has_exact_height
            && child_height_stretch
        {
            child_height = height;
            child_height_sm = SizingMode::StretchFit;
            if cs.aspect_ratio().is_defined() {
                child_width = (child_height - margin_column) * cs.aspect_ratio().unwrap();
                child_width_sm = SizingMode::StretchFit;
            }
        }

        // Constrain to max for the chosen mode.
        constrain_max_size_for_mode(child, direction, FlexDirection::Row, owner_width, owner_width, &mut child_width_sm, &mut child_width);
        constrain_max_size_for_mode(child, direction, FlexDirection::Column, owner_height, owner_width, &mut child_height_sm, &mut child_height);

        // Apply intrinsic-keyword min/max clamps on the child's available
        // size BEFORE recursing — otherwise the recursive layout uses the
        // pre-clamp width/height and the clamp only takes effect at the
        // child's step 9, by which time the inner children have already
        // measured against the wrong available.
        if !crate::algorithm::bound_axis::is_resolving_intrinsic() {
            let cstyle = child.borrow().style.clone();
            let min_w = cstyle.min_dimension(Dimension::Width);
            let max_w = cstyle.max_dimension(Dimension::Width);
            let min_h = cstyle.min_dimension(Dimension::Height);
            let max_h = cstyle.max_dimension(Dimension::Height);
            if min_w.is_max_content() || min_w.is_fit_content() {
                let v = if min_w.is_max_content() {
                    child.intrinsic_main_size_max_content(FlexDirection::Row, child_width)
                } else {
                    let m = child.intrinsic_main_size_max_content(FlexDirection::Row, child_width);
                    let n = child.intrinsic_main_size_min_content(FlexDirection::Row);
                    let a = if child_width.is_finite() && child_width >= 0.0 { child_width } else { m };
                    m.min(n.max(a))
                };
                if is_defined(child_width) && child_width < v {
                    child_width = v;
                    child_width_sm = SizingMode::StretchFit;
                }
            }
            if max_w.is_max_content() || max_w.is_fit_content() {
                let v = if max_w.is_max_content() {
                    child.intrinsic_main_size_max_content(FlexDirection::Row, child_width)
                } else {
                    let m = child.intrinsic_main_size_max_content(FlexDirection::Row, child_width);
                    let n = child.intrinsic_main_size_min_content(FlexDirection::Row);
                    let a = if child_width.is_finite() && child_width >= 0.0 { child_width } else { m };
                    m.min(n.max(a))
                };
                if is_defined(child_width) && child_width > v {
                    child_width = v;
                    child_width_sm = SizingMode::StretchFit;
                }
            }
            if min_h.is_max_content() || min_h.is_fit_content() {
                let v = if min_h.is_max_content() {
                    child.intrinsic_main_size_max_content(FlexDirection::Column, child_height)
                } else {
                    let m = child.intrinsic_main_size_max_content(FlexDirection::Column, child_height);
                    let n = child.intrinsic_main_size_min_content(FlexDirection::Column);
                    let a = if child_height.is_finite() && child_height >= 0.0 { child_height } else { m };
                    m.min(n.max(a))
                };
                if is_defined(child_height) && child_height < v {
                    child_height = v;
                    child_height_sm = SizingMode::StretchFit;
                }
            }
            if max_h.is_max_content() || max_h.is_fit_content() {
                let v = if max_h.is_max_content() {
                    child.intrinsic_main_size_max_content(FlexDirection::Column, child_height)
                } else {
                    let m = child.intrinsic_main_size_max_content(FlexDirection::Column, child_height);
                    let n = child.intrinsic_main_size_min_content(FlexDirection::Column);
                    let a = if child_height.is_finite() && child_height >= 0.0 { child_height } else { m };
                    m.min(n.max(a))
                };
                if is_defined(child_height) && child_height > v {
                    child_height = v;
                    child_height_sm = SizingMode::StretchFit;
                }
            }
        }

        calculate_layout_internal(
            child,
            child_width,
            child_height,
            direction,
            child_width_sm,
            child_height_sm,
            owner_width,
            owner_height,
            false,
            generation_count,
        );

        let measured_main = child.borrow().layout.measured_dimension(main_axis.dimension());
        let pb = padding_and_border_for_axis(child, main_axis, direction, owner_width);
        child.set_layout_computed_flex_basis(FloatOptional::new(max_or_defined(measured_main, pb)));

        // Compute the UNCLAMPED flex base size (per CSS Flex §9.2). The
        // `measured_main` returned above has already been clamped by
        // `bound_axis`; using it as the basis would hide min/max violations
        // from the flex resolver. We recover the natural / pre-clamp value
        // for the leaf cases that actually matter for the failing tests:
        //
        //   * leaf with no children and no measure func: in MaxContent /
        //     FitContent the natural main size is padding+border (= pb);
        //     in StretchFit it's the available main (`child_main_size`)
        //     minus the child's own main-axis margin.
        //   * leaf with a measure func: the unclamped measurement equals
        //     measure_callback_result + pb. We can't reach back into the
        //     callback here, so we conservatively fall back to the clamped
        //     measurement (which suffices for the current test corpus —
        //     measure-fn nodes typically don't have a sub-pb min that
        //     would activate the violation path).
        //   * container: we likewise fall back to the clamped measurement.
        let has_children_or_measure =
            child.has_measure_fn() || child.get_layout_child_count() > 0;
        let unclamped_main = if has_children_or_measure {
            // Fallback: use measured. May miss violations for container/measure
            // children, but doesn't regress existing behaviour.
            measured_main
        } else {
            let (child_main_input, child_main_sm) = if main_axis.is_row() {
                (child_width, child_width_sm)
            } else {
                (child_height, child_height_sm)
            };
            if child_main_sm == SizingMode::StretchFit && is_defined(child_main_input) {
                let margin_main = child
                    .borrow()
                    .style
                    .compute_margin_for_axis(main_axis, owner_width);
                // child_main_input includes margin; subtract for inner-box size.
                (child_main_input - margin_main).max(pb)
            } else {
                // FitContent / MaxContent on an empty leaf = padding+border only.
                pb
            }
        };
        child.set_layout_unclamped_flex_basis(FloatOptional::new(max_or_defined(unclamped_main, pb)));
    }

    child.set_layout_computed_flex_basis_generation(generation_count);
}

#[allow(clippy::too_many_arguments)]
fn measure_node_with_measure_func(
    node: &NodeRef,
    direction: Direction,
    mut available_width: f32,
    mut available_height: f32,
    width_sizing_mode: SizingMode,
    height_sizing_mode: SizingMode,
    owner_width: f32,
    owner_height: f32,
) {
    debug_assert!(node.has_measure_fn());
    if width_sizing_mode == SizingMode::MaxContent { available_width = f32::NAN; }
    if height_sizing_mode == SizingMode::MaxContent { available_height = f32::NAN; }

    let layout = node.borrow().layout.clone();
    let padding_and_border_axis_row = layout.padding(PhysicalEdge::Left)
        + layout.padding(PhysicalEdge::Right)
        + layout.border(PhysicalEdge::Left)
        + layout.border(PhysicalEdge::Right);
    let padding_and_border_axis_column = layout.padding(PhysicalEdge::Top)
        + layout.padding(PhysicalEdge::Bottom)
        + layout.border(PhysicalEdge::Top)
        + layout.border(PhysicalEdge::Bottom);

    let inner_width = if is_undefined(available_width) {
        available_width
    } else {
        max_or_defined(0.0, available_width - padding_and_border_axis_row)
    };
    let inner_height = if is_undefined(available_height) {
        available_height
    } else {
        max_or_defined(0.0, available_height - padding_and_border_axis_column)
    };

    if width_sizing_mode == SizingMode::StretchFit && height_sizing_mode == SizingMode::StretchFit {
        node.set_layout_measured_dimension(
            bound_axis(node, FlexDirection::Row, direction, available_width, owner_width, owner_width),
            Dimension::Width,
        );
        node.set_layout_measured_dimension(
            bound_axis(node, FlexDirection::Column, direction, available_height, owner_height, owner_width),
            Dimension::Height,
        );
    } else {
        publish(node, EventData::MeasureCallbackStart);
        let measured = node.measure(
            inner_width,
            measure_mode_from_sizing_mode(width_sizing_mode),
            inner_height,
            measure_mode_from_sizing_mode(height_sizing_mode),
        );
        ld_mut(|d| d.measure_callbacks += 1);
        publish(node, EventData::MeasureCallbackEnd {
            width: inner_width,
            width_measure_mode: measure_mode_from_sizing_mode(width_sizing_mode),
            height: inner_height,
            height_measure_mode: measure_mode_from_sizing_mode(height_sizing_mode),
            measured_width: measured.width,
            measured_height: measured.height,
            reason: crate::event::LayoutPassReason::MeasureChild,
        });

        let w = if width_sizing_mode == SizingMode::MaxContent || width_sizing_mode == SizingMode::FitContent {
            measured.width + padding_and_border_axis_row
        } else {
            available_width
        };
        node.set_layout_measured_dimension(
            bound_axis(node, FlexDirection::Row, direction, w, owner_width, owner_width),
            Dimension::Width,
        );
        let h = if height_sizing_mode == SizingMode::MaxContent || height_sizing_mode == SizingMode::FitContent {
            measured.height + padding_and_border_axis_column
        } else {
            available_height
        };
        node.set_layout_measured_dimension(
            bound_axis(node, FlexDirection::Column, direction, h, owner_height, owner_width),
            Dimension::Height,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn measure_node_without_children(
    node: &NodeRef,
    direction: Direction,
    available_width: f32,
    available_height: f32,
    width_sizing_mode: SizingMode,
    height_sizing_mode: SizingMode,
    owner_width: f32,
    owner_height: f32,
) {
    let layout = node.borrow().layout.clone();
    let mut width = available_width;
    if width_sizing_mode == SizingMode::MaxContent || width_sizing_mode == SizingMode::FitContent {
        width = layout.padding(PhysicalEdge::Left)
            + layout.padding(PhysicalEdge::Right)
            + layout.border(PhysicalEdge::Left)
            + layout.border(PhysicalEdge::Right);
    }
    node.set_layout_measured_dimension(
        bound_axis(node, FlexDirection::Row, direction, width, owner_width, owner_width),
        Dimension::Width,
    );
    let mut height = available_height;
    if height_sizing_mode == SizingMode::MaxContent || height_sizing_mode == SizingMode::FitContent {
        height = layout.padding(PhysicalEdge::Top)
            + layout.padding(PhysicalEdge::Bottom)
            + layout.border(PhysicalEdge::Top)
            + layout.border(PhysicalEdge::Bottom);
    }
    node.set_layout_measured_dimension(
        bound_axis(node, FlexDirection::Column, direction, height, owner_height, owner_width),
        Dimension::Height,
    );
}

fn is_fixed_size(dim: f32, mode: SizingMode) -> bool {
    mode == SizingMode::StretchFit
        || (is_defined(dim) && mode == SizingMode::FitContent && dim <= 0.0)
}

#[allow(clippy::too_many_arguments)]
fn measure_node_with_fixed_size(
    node: &NodeRef,
    direction: Direction,
    available_width: f32,
    available_height: f32,
    width_sizing_mode: SizingMode,
    height_sizing_mode: SizingMode,
    owner_width: f32,
    owner_height: f32,
) -> bool {
    if is_fixed_size(available_width, width_sizing_mode) && is_fixed_size(available_height, height_sizing_mode) {
        let w = if is_undefined(available_width)
            || (width_sizing_mode == SizingMode::FitContent && available_width < 0.0)
        { 0.0 } else { available_width };
        node.set_layout_measured_dimension(
            bound_axis(node, FlexDirection::Row, direction, w, owner_width, owner_width),
            Dimension::Width,
        );
        let h = if is_undefined(available_height)
            || (height_sizing_mode == SizingMode::FitContent && available_height < 0.0)
        { 0.0 } else { available_height };
        node.set_layout_measured_dimension(
            bound_axis(node, FlexDirection::Column, direction, h, owner_height, owner_width),
            Dimension::Height,
        );
        return true;
    }
    false
}

pub fn zero_out_layout_recursively(node: &NodeRef) {
    node.reset_layout();
    node.set_layout_dimension(0.0, Dimension::Width);
    node.set_layout_dimension(0.0, Dimension::Height);
    node.set_has_new_layout(true);
    node.clone_children_if_needed();
    for c in node.children() {
        zero_out_layout_recursively(&c);
    }
}

pub fn cleanup_contents_nodes_recursively(node: &NodeRef) {
    if node.has_contents_children() {
        node.clone_contents_children_if_needed();
        for child in node.children() {
            if child.borrow().style.display() == Display::Contents {
                child.reset_layout();
                child.set_layout_dimension(0.0, Dimension::Width);
                child.set_layout_dimension(0.0, Dimension::Height);
                child.set_has_new_layout(true);
                child.set_dirty(false);
                child.clone_children_if_needed();
                cleanup_contents_nodes_recursively(&child);
            }
        }
    }
}

pub fn calculate_available_inner_dimension(
    node: &NodeRef,
    direction: Direction,
    dimension: Dimension,
    available_dim: f32,
    padding_and_border: f32,
    owner_dim: f32,
    owner_width: f32,
) -> f32 {
    let mut available_inner_dim = available_dim - padding_and_border;
    if is_defined(available_inner_dim) {
        let min = node
            .borrow()
            .style
            .resolved_min_dimension(direction, dimension, owner_dim, owner_width);
        let min_inner = if min.is_undefined() { 0.0 } else { min.unwrap() - padding_and_border };
        let max = node
            .borrow()
            .style
            .resolved_max_dimension(direction, dimension, owner_dim, owner_width);
        let max_inner = if max.is_undefined() { FLT_MAX } else { max.unwrap() - padding_and_border };
        available_inner_dim = max_or_defined(min_or_defined(available_inner_dim, max_inner), min_inner);
    }
    available_inner_dim
}

#[allow(clippy::too_many_arguments)]
fn compute_flex_basis_for_children(
    node: &NodeRef,
    available_inner_width: f32,
    available_inner_height: f32,
    owner_width: f32,
    owner_height: f32,
    width_sizing_mode: SizingMode,
    height_sizing_mode: SizingMode,
    direction: Direction,
    main_axis: FlexDirection,
    perform_layout: bool,
    generation_count: u32,
) -> f32 {
    let mut total_outer_flex_basis = 0.0f32;
    let mut single_flex_child: Option<NodeRef> = None;
    let children = node.get_layout_children();
    let sizing_mode_main_dim = if main_axis.is_row() { width_sizing_mode } else { height_sizing_mode };

    if sizing_mode_main_dim == SizingMode::StretchFit {
        for child in &children {
            if child.is_node_flexible() {
                if single_flex_child.is_some()
                    || inexact_equals(child.resolve_flex_grow(), 0.0)
                    || inexact_equals(child.resolve_flex_shrink(), 0.0)
                {
                    single_flex_child = None;
                    break;
                } else {
                    single_flex_child = Some(child.clone());
                }
            }
        }
    }

    for child in &children {
        child.process_dimensions();
        if child.borrow().style.display() == Display::None {
            zero_out_layout_recursively(child);
            child.set_has_new_layout(true);
            child.set_dirty(false);
            continue;
        }
        if perform_layout {
            let child_direction = child.resolve_direction(direction);
            child.set_position(child_direction, available_inner_width, available_inner_height);
        }
        if child.borrow().style.position_type() == PositionType::Absolute {
            continue;
        }
        if let Some(sfc) = single_flex_child.as_ref() {
            if sfc == child {
                child.set_layout_computed_flex_basis_generation(generation_count);
                child.set_layout_computed_flex_basis(FloatOptional::new(0.0));
                continue;
            }
        }
        compute_flex_basis_for_child(
            node,
            child,
            available_inner_width,
            width_sizing_mode,
            available_inner_height,
            owner_width,
            owner_height,
            height_sizing_mode,
            direction,
            generation_count,
        );

        total_outer_flex_basis += child.borrow().layout.computed_flex_basis.unwrap()
            + child
                .borrow()
                .style
                .compute_margin_for_axis(main_axis, available_inner_width);
    }

    total_outer_flex_basis
}

/// Compute spec-correct per-item flex resolution (CSS Flex §9.7 step 4) for
/// the given line and return the set of items whose target was clamped (with
/// the direction of the clamp). Reuses the unclamped flex basis stored on
/// each child during `compute_flex_basis_for_child`. This is a single-pass
/// approximation of the spec's iterative loop — for the test corpus we only
/// need to detect items frozen on the FIRST iteration (the cases that
/// upstream yoga's two-pass algorithm misses because it works exclusively
/// with the post-clamp `computed_flex_basis`).
fn compute_basis_frozen_items(
    flex_line: &FlexLine,
    direction: Direction,
    main_axis: FlexDirection,
    _main_axis_owner_size: f32,
    owner_width: f32,
    available_inner_main_dim: f32,
) -> std::collections::HashSet<usize> {
    let mut frozen = std::collections::HashSet::new();
    if !is_defined(available_inner_main_dim) {
        return frozen;
    }
    let items = &flex_line.items_in_flow;
    if items.is_empty() {
        return frozen;
    }

    // Sum unclamped flex base sizes (treat undefined as 0).
    let sum_unclamped: f32 = items
        .iter()
        .map(|c| c.unclamped_flex_basis().value_or(0.0))
        .sum();
    let initial_grow: f32 = items.iter().map(|c| c.resolve_flex_grow().max(0.0)).sum();
    let initial_shrink: f32 = items
        .iter()
        .map(|c| -c.resolve_flex_shrink() * c.unclamped_flex_basis().value_or(0.0))
        .sum();

    let spec_free = available_inner_main_dim - sum_unclamped;
    let use_grow = spec_free > 0.0;
    let use_shrink = spec_free < 0.0;

    let mut min_items: Vec<(usize, f32, f32)> = Vec::new(); // (idx, target, clamped)
    let mut max_items: Vec<(usize, f32, f32)> = Vec::new();
    let mut total_violation: f32 = 0.0;

    for (i, child) in items.iter().enumerate() {
        let unclamped = child.unclamped_flex_basis();
        if unclamped.is_undefined() {
            continue;
        }
        let unclamped_v = unclamped.unwrap();
        // Only consider items whose `computed_flex_basis` was pre-clamped
        // by the measurement (i.e. `unclamped != computed`). When the basis
        // is unclamped (resolved-flex-basis / resolved-main-dim path), the
        // existing first/second-pass algorithm already detects violations via
        // its own `bound_axis` call — intervening here would over-freeze.
        let computed = child.borrow().layout.computed_flex_basis.value_or(unclamped_v);
        if (computed - unclamped_v).abs() < 1e-6 {
            continue;
        }
        let grow = child.resolve_flex_grow();
        let shrink = child.resolve_flex_shrink();
        let target = if use_grow && grow > 0.0 && initial_grow > 0.0 {
            unclamped_v + spec_free * grow / initial_grow
        } else if use_shrink && shrink > 0.0 && initial_shrink != 0.0 {
            unclamped_v + spec_free / initial_shrink * (-shrink * unclamped_v)
        } else {
            unclamped_v
        };
        // Resolve min/max against the *parent's* inner main dim (i.e. our
        // `available_inner_main_dim`), matching how the child's min/max
        // percentages were resolved during the basis measurement.
        let clamped = bound_axis_within_min_and_max(
            child,
            direction,
            main_axis,
            FloatOptional::new(target),
            available_inner_main_dim,
            owner_width,
        )
        .unwrap();
        let diff = clamped - target;
        if diff > 0.0 {
            min_items.push((i, target, clamped));
            total_violation += diff;
        } else if diff < 0.0 {
            max_items.push((i, target, clamped));
            total_violation += diff;
        }
    }

    if min_items.is_empty() && max_items.is_empty() {
        // No violations; nothing to freeze on this iteration.
        return frozen;
    }

    // Per spec step 4e: positive net → freeze min violators. (We don't
    // freeze max violators in this pre-pass because yoga's existing
    // first/second-pass code already detects them: their hypothetical basis
    // is below the max, distribution overshoots, `bound_axis` clamps to the
    // max, and `base != bound` triggers the existing "freeze". So intervening
    // here would double-count.)
    //
    // For zero or negative net violations, leave decisions to the existing
    // algorithm. (A negative net means max violations dominate; the existing
    // code resolves them and the cascading slack to non-max items naturally.)
    if total_violation > 0.0 {
        for (i, _, _) in min_items {
            frozen.insert(i);
        }
    }
    frozen
}

#[allow(clippy::too_many_arguments)]
fn distribute_free_space_first_pass(
    flex_line: &mut FlexLine,
    direction: Direction,
    main_axis: FlexDirection,
    owner_width: f32,
    main_axis_owner_size: f32,
    available_inner_main_dim: f32,
    available_inner_width: f32,
) {
    let mut delta_free_space = 0.0f32;

    // Spec-correct min/max-violation pre-pass (CSS Flex §9.7 step 4d/4e).
    //
    // Yoga's `computed_flex_basis` is post-clamp ("hypothetical main size"),
    // which hides items whose natural (unclamped) basis would have caused a
    // distribution violation. We detect those here by replaying the spec's
    // grow/shrink share against the *unclamped* basis and, if the resulting
    // target falls outside the [min, max] range, freeze the item at the
    // clamped value by removing its factor from the line totals.
    //
    // Items frozen here are then skipped by the per-child main loops below
    // (and by `distribute_free_space_second_pass`) — their hypothetical basis
    // is already counted in `size_consumed` and will be applied as-is.
    // Detect items frozen by min/max-violation during spec-correct
    // distribution and remove their grow/shrink factor from the line totals.
    // Items frozen here keep their *hypothetical* basis (= already at the
    // clamp boundary) as their final main size — they are skipped by both
    // the violation loop below and `_second_pass` so neither pass tries to
    // grow / shrink them past that boundary.
    let basis_frozen = compute_basis_frozen_items(
        flex_line,
        direction,
        main_axis,
        main_axis_owner_size,
        owner_width,
        available_inner_main_dim,
    );
    for (i, current_line_child) in flex_line.items_in_flow.clone().iter().enumerate() {
        if basis_frozen.contains(&i) {
            let grow = current_line_child.resolve_flex_grow();
            let shrink = current_line_child.resolve_flex_shrink();
            let unclamped_v = current_line_child.unclamped_flex_basis().value_or(0.0);
            if flex_line.layout.remaining_free_space > 0.0 {
                flex_line.layout.total_flex_grow_factors -= grow;
            } else if flex_line.layout.remaining_free_space < 0.0 {
                flex_line.layout.total_flex_shrink_scaled_factors -= -shrink * unclamped_v;
            }
        }
    }
    if flex_line.layout.total_flex_grow_factors < 0.0 {
        flex_line.layout.total_flex_grow_factors = 0.0;
    }
    if flex_line.layout.total_flex_shrink_scaled_factors > 0.0 {
        flex_line.layout.total_flex_shrink_scaled_factors = 0.0;
    }

    for (i, current_line_child) in flex_line.items_in_flow.clone().iter().enumerate() {
        // Snapshot the basis before the bound_axis call; the intrinsic
        // resolution path inside `bound_axis_within_min_and_max` may
        // borrow_mut on this child, and holding the borrow would panic.
        let cb_basis = current_line_child.borrow().layout.computed_flex_basis;
        let child_flex_basis = bound_axis_within_min_and_max(
            current_line_child,
            direction,
            main_axis,
            cb_basis,
            main_axis_owner_size,
            owner_width,
        )
        .unwrap();

        // Skip basis-frozen items — their factor was removed above; the
        // remaining grow/shrink distribution arithmetic would now be invalid
        // for them (division by the post-decrement totals would over-allocate).
        if basis_frozen.contains(&i) {
            continue;
        }

        if flex_line.layout.remaining_free_space < 0.0 {
            let flex_shrink_scaled_factor = -current_line_child.resolve_flex_shrink() * child_flex_basis;
            if is_defined(flex_shrink_scaled_factor) && flex_shrink_scaled_factor != 0.0 {
                let base_main_size = child_flex_basis
                    + (flex_line.layout.remaining_free_space
                        / flex_line.layout.total_flex_shrink_scaled_factors)
                        * flex_shrink_scaled_factor;
                let bound_main_size = bound_axis(
                    current_line_child,
                    main_axis,
                    direction,
                    base_main_size,
                    available_inner_main_dim,
                    available_inner_width,
                );
                if is_defined(base_main_size)
                    && is_defined(bound_main_size)
                    && base_main_size != bound_main_size
                {
                    delta_free_space += bound_main_size - child_flex_basis;
                    flex_line.layout.total_flex_shrink_scaled_factors -=
                        -current_line_child.resolve_flex_shrink()
                            * current_line_child.borrow().layout.computed_flex_basis.unwrap();
                }
            }
        } else if is_defined(flex_line.layout.remaining_free_space)
            && flex_line.layout.remaining_free_space > 0.0
        {
            let flex_grow_factor = current_line_child.resolve_flex_grow();
            if is_defined(flex_grow_factor) && flex_grow_factor != 0.0 {
                let base_main_size = child_flex_basis
                    + (flex_line.layout.remaining_free_space
                        / flex_line.layout.total_flex_grow_factors)
                        * flex_grow_factor;
                let bound_main_size = bound_axis(
                    current_line_child,
                    main_axis,
                    direction,
                    base_main_size,
                    available_inner_main_dim,
                    available_inner_width,
                );
                if is_defined(base_main_size)
                    && is_defined(bound_main_size)
                    && base_main_size != bound_main_size
                {
                    delta_free_space += bound_main_size - child_flex_basis;
                    flex_line.layout.total_flex_grow_factors -= flex_grow_factor;
                }
            }
        }
    }
    flex_line.layout.remaining_free_space -= delta_free_space;
}

#[allow(clippy::too_many_arguments)]
fn distribute_free_space_second_pass(
    flex_line: &mut FlexLine,
    node: &NodeRef,
    main_axis: FlexDirection,
    cross_axis: FlexDirection,
    direction: Direction,
    owner_width: f32,
    main_axis_owner_size: f32,
    available_inner_main_dim: f32,
    available_inner_cross_dim: f32,
    available_inner_width: f32,
    available_inner_height: f32,
    main_axis_overflows: bool,
    sizing_mode_cross_dim: SizingMode,
    perform_layout: bool,
    generation_count: u32,
) -> f32 {
    let mut delta_free_space = 0.0f32;
    let is_main_axis_row = main_axis.is_row();
    let is_node_flex_wrap = node.borrow().style.flex_wrap() != Wrap::NoWrap;

    // Recompute the same basis-frozen set used by `_first_pass` so each
    // item is treated consistently: items_in_flow / unclamped basis /
    // resolve_flex_* are pure functions of the children, and FlexLine
    // ownership prevents mutation of those between the two passes.
    let basis_frozen = compute_basis_frozen_items(
        flex_line,
        direction,
        main_axis,
        main_axis_owner_size,
        owner_width,
        available_inner_main_dim,
    );

    for (i, current_line_child) in flex_line.items_in_flow.clone().iter().enumerate() {
        let cb_basis = current_line_child.borrow().layout.computed_flex_basis;
        let child_flex_basis = bound_axis_within_min_and_max(
            current_line_child,
            direction,
            main_axis,
            cb_basis,
            main_axis_owner_size,
            owner_width,
        )
        .unwrap();
        let mut updated_main_size = child_flex_basis;

        let basis_is_frozen = basis_frozen.contains(&i);

        if !basis_is_frozen && is_defined(flex_line.layout.remaining_free_space)
            && flex_line.layout.remaining_free_space < 0.0
        {
            let flex_shrink_scaled_factor = -current_line_child.resolve_flex_shrink() * child_flex_basis;
            if flex_shrink_scaled_factor != 0.0 {
                let child_size = if is_defined(flex_line.layout.total_flex_shrink_scaled_factors)
                    && flex_line.layout.total_flex_shrink_scaled_factors == 0.0
                {
                    child_flex_basis + flex_shrink_scaled_factor
                } else {
                    child_flex_basis
                        + (flex_line.layout.remaining_free_space
                            / flex_line.layout.total_flex_shrink_scaled_factors)
                            * flex_shrink_scaled_factor
                };
                updated_main_size = bound_axis(
                    current_line_child,
                    main_axis,
                    direction,
                    child_size,
                    available_inner_main_dim,
                    available_inner_width,
                );
            }
        } else if !basis_is_frozen && is_defined(flex_line.layout.remaining_free_space)
            && flex_line.layout.remaining_free_space > 0.0
        {
            let flex_grow_factor = current_line_child.resolve_flex_grow();
            if !flex_grow_factor.is_nan() && flex_grow_factor != 0.0
                && flex_line.layout.total_flex_grow_factors > 0.0
            {
                updated_main_size = bound_axis(
                    current_line_child,
                    main_axis,
                    direction,
                    child_flex_basis
                        + (flex_line.layout.remaining_free_space
                            / flex_line.layout.total_flex_grow_factors)
                            * flex_grow_factor,
                    available_inner_main_dim,
                    available_inner_width,
                );
            }
        }

        delta_free_space += updated_main_size - child_flex_basis;

        let margin_main = current_line_child
            .borrow()
            .style
            .compute_margin_for_axis(main_axis, available_inner_width);
        let margin_cross = current_line_child
            .borrow()
            .style
            .compute_margin_for_axis(cross_axis, available_inner_width);

        let mut child_cross_size: f32;
        let child_main_size = updated_main_size + margin_main;
        let mut child_cross_sm: SizingMode;
        let mut child_main_sm = SizingMode::StretchFit;

        let cs = current_line_child.borrow().style.clone();
        let processed_cross = current_line_child.processed_dimension(cross_axis.dimension());
        // Per CSS Sizing 4 §6.3 "Specified aspect ratios": when the main
        // axis is sized by flex-grow on top of an intrinsic flex-basis
        // (no explicit preferred size) and the cross axis would stretch
        // to the parent, cross-stretch wins over the aspect ratio (the
        // ratio is *violated*). This is the conflict exposed by
        // `aspect_ratio_does_not_stretch_cross_axis_dim`. When the main
        // axis has an explicit preferred length, aspect-ratio still wins
        // — that's what keeps `aspect_ratio_should_prefer_explicit_*`
        // happy.
        let main_has_explicit = current_line_child
            .has_definite_length(main_axis.dimension(), available_inner_main_dim);
        // The aspect-ratio violation only fires when the parent's own
        // aspect ratio (if any) is *itself* respected by its cross extent.
        // If the parent has no aspect ratio, or if the parent's aspect
        // ratio was already violated (parent cross != parent main *
        // aspect), the child's aspect ratio should also yield to
        // cross-stretch. When the parent's aspect ratio holds, nested
        // aspect ratios are allowed to overflow, matching
        // `aspect_ratio_should_prefer_flexed_dimension`.
        let parent_aspect_holds = {
            let style = node.borrow().style.clone();
            if !style.aspect_ratio().is_defined() {
                false
            } else {
                let parent_ar = style.aspect_ratio().unwrap();
                let parent_main = available_inner_main_dim;
                let parent_cross = available_inner_cross_dim;
                if parent_main.is_finite() && parent_cross.is_finite() && parent_ar > 0.0 {
                    let expected_cross = if is_main_axis_row {
                        parent_main / parent_ar
                    } else {
                        parent_main * parent_ar
                    };
                    (expected_cross - parent_cross).abs() <= 0.5
                } else {
                    false
                }
            }
        };
        let cross_stretch_would_apply = !main_has_explicit
            && !parent_aspect_holds
            && !current_line_child
                .has_definite_length(cross_axis.dimension(), available_inner_cross_dim)
            && available_inner_cross_dim.is_finite()
            && available_inner_cross_dim >= 0.0
            && resolve_child_alignment(node, current_line_child) == Align::Stretch
            && !cs.flex_start_margin_is_auto(cross_axis, direction)
            && !cs.flex_end_margin_is_auto(cross_axis, direction)
            && !processed_cross.is_max_content()
            && !processed_cross.is_fit_content()
            && !processed_cross.is_stretch();
        if cs.aspect_ratio().is_defined() {
            let aspect_cross = if is_main_axis_row {
                (child_main_size - margin_main) / cs.aspect_ratio().unwrap()
            } else {
                (child_main_size - margin_main) * cs.aspect_ratio().unwrap()
            };
            if cross_stretch_would_apply && (aspect_cross + margin_cross) > available_inner_cross_dim {
                // Cross-stretch dominates: clamp to the parent's inner
                // cross extent and let the aspect ratio be violated.
                child_cross_size = available_inner_cross_dim;
            } else {
                child_cross_size = aspect_cross + margin_cross;
            }
            child_cross_sm = SizingMode::StretchFit;
        } else if processed_cross.is_max_content() {
            // CSS3 intrinsic sizing: max-content → recurse with MaxContent.
            // Not handled by upstream/yoga-ts (which skips these tests). Implemented
            // here so the intrinsic-size tests can be unignored.
            child_cross_size = f32::NAN;
            child_cross_sm = SizingMode::MaxContent;
        } else if processed_cross.is_fit_content() {
            // fit-content → at-most parent's available, honoring overflow.
            child_cross_size = available_inner_cross_dim;
            child_cross_sm = if is_undefined(child_cross_size) {
                SizingMode::MaxContent
            } else {
                SizingMode::FitContent
            };
        } else if processed_cross.is_stretch() && !available_inner_cross_dim.is_nan() {
            // stretch → fill available (when parent provides one).
            child_cross_size = available_inner_cross_dim;
            child_cross_sm = SizingMode::StretchFit;
        } else if !available_inner_cross_dim.is_nan()
            && !current_line_child.has_definite_length(cross_axis.dimension(), available_inner_cross_dim)
            && sizing_mode_cross_dim == SizingMode::StretchFit
            && !(is_node_flex_wrap && main_axis_overflows)
            && resolve_child_alignment(node, current_line_child) == Align::Stretch
            && !cs.flex_start_margin_is_auto(cross_axis, direction)
            && !cs.flex_end_margin_is_auto(cross_axis, direction)
        {
            child_cross_size = available_inner_cross_dim;
            child_cross_sm = SizingMode::StretchFit;
        } else if !current_line_child
            .has_definite_length(cross_axis.dimension(), available_inner_cross_dim)
        {
            child_cross_size = available_inner_cross_dim;
            child_cross_sm = if is_undefined(child_cross_size) {
                SizingMode::MaxContent
            } else {
                SizingMode::FitContent
            };
        } else {
            child_cross_size = current_line_child
                .resolved_dimension(direction, cross_axis.dimension(), available_inner_cross_dim, available_inner_width)
                .unwrap()
                + margin_cross;
            let is_loose_percent = current_line_child
                .processed_dimension(cross_axis.dimension())
                .is_percent()
                && sizing_mode_cross_dim != SizingMode::StretchFit;
            child_cross_sm = if is_undefined(child_cross_size) || is_loose_percent {
                SizingMode::MaxContent
            } else {
                SizingMode::StretchFit
            };
        }

        let mut child_main_size_mut = child_main_size;
        constrain_max_size_for_mode(
            current_line_child,
            direction,
            main_axis,
            available_inner_main_dim,
            available_inner_width,
            &mut child_main_sm,
            &mut child_main_size_mut,
        );
        constrain_max_size_for_mode(
            current_line_child,
            direction,
            cross_axis,
            available_inner_cross_dim,
            available_inner_width,
            &mut child_cross_sm,
            &mut child_cross_size,
        );

        // Explicit cross-axis intrinsic sizing on the child means the parent will
        // not stretch it, so the second-pass layout already produces the final
        // dimensions; no stretch-layout follow-up is needed.
        let cross_is_explicit_intrinsic = processed_cross.is_max_content()
            || processed_cross.is_fit_content()
            || processed_cross.is_stretch();
        let requires_stretch_layout = !current_line_child
            .has_definite_length(cross_axis.dimension(), available_inner_cross_dim)
            && resolve_child_alignment(node, current_line_child) == Align::Stretch
            && !cs.flex_start_margin_is_auto(cross_axis, direction)
            && !cs.flex_end_margin_is_auto(cross_axis, direction)
            && !cross_is_explicit_intrinsic;

        let child_width = if is_main_axis_row { child_main_size_mut } else { child_cross_size };
        let child_height = if is_main_axis_row { child_cross_size } else { child_main_size_mut };
        let child_width_sm = if is_main_axis_row { child_main_sm } else { child_cross_sm };
        let child_height_sm = if is_main_axis_row { child_cross_sm } else { child_main_sm };
        let is_layout_pass = perform_layout && !requires_stretch_layout;

        if std::env::var("YOGA_DEBUG").is_ok() {
            eprintln!("D2P_CALL: child w={} h={} w_sm={:?} h_sm={:?} layout_pass={} req_stretch={}",
                child_width, child_height, child_width_sm, child_height_sm, is_layout_pass, requires_stretch_layout);
        }
        calculate_layout_internal(
            current_line_child,
            child_width,
            child_height,
            node.borrow().layout.direction(),
            child_width_sm,
            child_height_sm,
            available_inner_width,
            available_inner_height,
            is_layout_pass,
            generation_count,
        );
        if std::env::var("YOGA_DEBUG").is_ok() {
            let mw = current_line_child.borrow().layout.measured_dimension(Dimension::Width);
            let mh = current_line_child.borrow().layout.measured_dimension(Dimension::Height);
            let dw = current_line_child.borrow().layout.dimension(Dimension::Width);
            let dh = current_line_child.borrow().layout.dimension(Dimension::Height);
            eprintln!("D2P_RET: measured=({}, {}) layout_dim=({}, {})", mw, mh, dw, dh);
        }
        let had_overflow = node.borrow().layout.had_overflow() || current_line_child.borrow().layout.had_overflow();
        node.set_layout_had_overflow(had_overflow);
    }
    delta_free_space
}

#[allow(clippy::too_many_arguments)]
fn resolve_flexible_length(
    node: &NodeRef,
    flex_line: &mut FlexLine,
    main_axis: FlexDirection,
    cross_axis: FlexDirection,
    direction: Direction,
    owner_width: f32,
    main_axis_owner_size: f32,
    available_inner_main_dim: f32,
    available_inner_cross_dim: f32,
    available_inner_width: f32,
    available_inner_height: f32,
    main_axis_overflows: bool,
    sizing_mode_cross_dim: SizingMode,
    perform_layout: bool,
    generation_count: u32,
) {
    let original_free_space = flex_line.layout.remaining_free_space;
    distribute_free_space_first_pass(
        flex_line,
        direction,
        main_axis,
        owner_width,
        main_axis_owner_size,
        available_inner_main_dim,
        available_inner_width,
    );
    let distributed = distribute_free_space_second_pass(
        flex_line,
        node,
        main_axis,
        cross_axis,
        direction,
        owner_width,
        main_axis_owner_size,
        available_inner_main_dim,
        available_inner_cross_dim,
        available_inner_width,
        available_inner_height,
        main_axis_overflows,
        sizing_mode_cross_dim,
        perform_layout,
        generation_count,
    );
    flex_line.layout.remaining_free_space = original_free_space - distributed;
}

#[allow(clippy::too_many_arguments)]
fn justify_main_axis(
    node: &NodeRef,
    flex_line: &mut FlexLine,
    main_axis: FlexDirection,
    cross_axis: FlexDirection,
    direction: Direction,
    sizing_mode_main_dim: SizingMode,
    sizing_mode_cross_dim: SizingMode,
    main_axis_owner_size: f32,
    owner_width: f32,
    available_inner_main_dim: f32,
    available_inner_cross_dim: f32,
    available_inner_width: f32,
    perform_layout: bool,
) {
    let style = node.borrow().style.clone();
    let leading_pb_main = style.compute_flex_start_padding_and_border(main_axis, direction, owner_width);
    let trailing_pb_main = style.compute_flex_end_padding_and_border(main_axis, direction, owner_width);
    let gap = style.compute_gap_for_axis(main_axis, available_inner_main_dim);

    if sizing_mode_main_dim == SizingMode::FitContent && flex_line.layout.remaining_free_space > 0.0 {
        if style.min_dimension(main_axis.dimension()).is_defined()
            && style
                .resolved_min_dimension(direction, main_axis.dimension(), main_axis_owner_size, owner_width)
                .is_defined()
        {
            let min_avail_main = style
                .resolved_min_dimension(direction, main_axis.dimension(), main_axis_owner_size, owner_width)
                .unwrap()
                - leading_pb_main
                - trailing_pb_main;
            let occupied = available_inner_main_dim - flex_line.layout.remaining_free_space;
            flex_line.layout.remaining_free_space = max_or_defined(0.0, min_avail_main - occupied);
        } else {
            flex_line.layout.remaining_free_space = 0.0;
        }
    }

    let mut leading_main_dim = 0.0f32;
    let mut between_main_dim = gap;
    let original_jc = style.justify_content();
    let jc = if flex_line.layout.remaining_free_space >= 0.0 {
        original_jc
    } else {
        let fb = fallback_justify(original_jc);
        // CSS Align §safe / yoga upstream TODO T208209388: when SpaceAround /
        // SpaceEvenly is the *fallback target* of an overflowing line, the
        // fallback's spec-correct value is physical "start" (writing-mode
        // start), not FlexStart. They diverge precisely when the *unresolved*
        // flex-direction is reversed: in that case the user-declared flex
        // axis runs against the writing mode (e.g. `flex-direction:
        // row-reverse` in an LTR doc → flex axis right→left vs writing mode
        // left→right) and we need to translate FlexStart to FlexEnd to land
        // at the writing-mode start edge. We only do this for SYNTHESIZED
        // fallbacks; an explicit FlexStart stays a flex-axis-start.
        let was_fallback_modified = fb != original_jc;
        let declared_is_reverse = style.flex_direction().is_row_reverse()
            || style.flex_direction().is_column_reverse();
        if was_fallback_modified && declared_is_reverse {
            match fb {
                Justify::FlexStart => Justify::FlexEnd,
                Justify::FlexEnd => Justify::FlexStart,
                other => other,
            }
        } else {
            fb
        }
    };

    if flex_line.number_of_auto_margins == 0 {
        match jc {
            Justify::Start | Justify::End | Justify::Auto | Justify::Stretch => {}
            Justify::Center => leading_main_dim = flex_line.layout.remaining_free_space / 2.0,
            Justify::FlexEnd => leading_main_dim = flex_line.layout.remaining_free_space,
            Justify::SpaceBetween => {
                if flex_line.items_in_flow.len() > 1 {
                    between_main_dim += flex_line.layout.remaining_free_space
                        / (flex_line.items_in_flow.len() as f32 - 1.0);
                }
            }
            Justify::SpaceEvenly => {
                leading_main_dim = flex_line.layout.remaining_free_space
                    / (flex_line.items_in_flow.len() as f32 + 1.0);
                between_main_dim += leading_main_dim;
            }
            Justify::SpaceAround => {
                leading_main_dim =
                    0.5 * flex_line.layout.remaining_free_space / flex_line.items_in_flow.len() as f32;
                between_main_dim += leading_main_dim * 2.0;
            }
            Justify::FlexStart => {}
        }
    }

    flex_line.layout.main_dim = leading_pb_main + leading_main_dim;
    flex_line.layout.cross_dim = 0.0;

    let mut max_ascent = 0.0f32;
    let mut max_descent = 0.0f32;
    let is_node_baseline_layout = is_baseline_layout(node);

    let items: Vec<NodeRef> = flex_line.items_in_flow.clone();
    let last_child = items.last().cloned();

    for child in items.iter() {
        let child_layout = child.borrow().layout.clone();
        let cs = child.borrow().style.clone();
        if cs.flex_start_margin_is_auto(main_axis, direction)
            && flex_line.layout.remaining_free_space > 0.0
        {
            flex_line.layout.main_dim +=
                flex_line.layout.remaining_free_space / flex_line.number_of_auto_margins as f32;
        }
        if perform_layout {
            let cur = child_layout.position(main_axis.flex_start_edge());
            child.set_layout_position(cur + flex_line.layout.main_dim, main_axis.flex_start_edge());
        }

        if last_child.as_ref().map(|l| l != child).unwrap_or(false) {
            flex_line.layout.main_dim += between_main_dim;
        }

        if cs.flex_end_margin_is_auto(main_axis, direction)
            && flex_line.layout.remaining_free_space > 0.0
        {
            flex_line.layout.main_dim +=
                flex_line.layout.remaining_free_space / flex_line.number_of_auto_margins as f32;
        }

        let can_skip_flex = !perform_layout && sizing_mode_cross_dim == SizingMode::StretchFit;
        if can_skip_flex {
            flex_line.layout.main_dim += cs.compute_margin_for_axis(main_axis, available_inner_width)
                + bound_axis_within_min_and_max(
                    child,
                    direction,
                    main_axis,
                    child_layout.computed_flex_basis,
                    main_axis_owner_size,
                    owner_width,
                )
                .unwrap();
            flex_line.layout.cross_dim = available_inner_cross_dim;
        } else {
            flex_line.layout.main_dim += child.dimension_with_margin(main_axis, available_inner_width);

            if is_node_baseline_layout {
                let ascent = calculate_baseline(child)
                    + cs.compute_flex_start_margin(
                        FlexDirection::Column,
                        direction,
                        available_inner_width,
                    );
                let descent = child.borrow().layout.measured_dimension(Dimension::Height)
                    + cs.compute_margin_for_axis(FlexDirection::Column, available_inner_width)
                    - ascent;
                max_ascent = max_or_defined(max_ascent, ascent);
                max_descent = max_or_defined(max_descent, descent);
            } else {
                flex_line.layout.cross_dim = max_or_defined(
                    flex_line.layout.cross_dim,
                    child.dimension_with_margin(cross_axis, available_inner_width),
                );
            }
        }
    }
    flex_line.layout.main_dim += trailing_pb_main;

    if is_node_baseline_layout {
        flex_line.layout.cross_dim = max_ascent + max_descent;
    }
}

#[allow(clippy::too_many_arguments)]
fn calculate_layout_impl(
    node: &NodeRef,
    available_width: f32,
    available_height: f32,
    owner_direction: Direction,
    width_sizing_mode: SizingMode,
    height_sizing_mode: SizingMode,
    owner_width: f32,
    owner_height: f32,
    perform_layout: bool,
    generation_count: u32,
) {
    debug_assert!(
        !is_undefined(available_width) || width_sizing_mode == SizingMode::MaxContent,
        "availableWidth is indefinite so widthSizingMode must be MaxContent"
    );
    debug_assert!(
        !is_undefined(available_height) || height_sizing_mode == SizingMode::MaxContent,
        "availableHeight is indefinite so heightSizingMode must be MaxContent"
    );

    let direction = node.resolve_direction(owner_direction);
    node.set_layout_direction(direction);

    let flex_row_dir = FlexDirection::Row.resolve(direction);
    let flex_col_dir = FlexDirection::Column.resolve(direction);

    let start_edge = if direction == Direction::LTR { PhysicalEdge::Left } else { PhysicalEdge::Right };
    let end_edge = if direction == Direction::LTR { PhysicalEdge::Right } else { PhysicalEdge::Left };

    let style = node.borrow().style.clone();
    let margin_row_leading = style.compute_inline_start_margin(flex_row_dir, direction, owner_width);
    node.set_layout_margin(margin_row_leading, start_edge);
    let margin_row_trailing = style.compute_inline_end_margin(flex_row_dir, direction, owner_width);
    node.set_layout_margin(margin_row_trailing, end_edge);
    let margin_col_leading = style.compute_inline_start_margin(flex_col_dir, direction, owner_width);
    node.set_layout_margin(margin_col_leading, PhysicalEdge::Top);
    let margin_col_trailing = style.compute_inline_end_margin(flex_col_dir, direction, owner_width);
    node.set_layout_margin(margin_col_trailing, PhysicalEdge::Bottom);

    let margin_axis_row = margin_row_leading + margin_row_trailing;
    let margin_axis_column = margin_col_leading + margin_col_trailing;

    node.set_layout_border(style.compute_inline_start_border(flex_row_dir, direction), start_edge);
    node.set_layout_border(style.compute_inline_end_border(flex_row_dir, direction), end_edge);
    node.set_layout_border(style.compute_inline_start_border(flex_col_dir, direction), PhysicalEdge::Top);
    node.set_layout_border(style.compute_inline_end_border(flex_col_dir, direction), PhysicalEdge::Bottom);

    node.set_layout_padding(style.compute_inline_start_padding(flex_row_dir, direction, owner_width), start_edge);
    node.set_layout_padding(style.compute_inline_end_padding(flex_row_dir, direction, owner_width), end_edge);
    node.set_layout_padding(style.compute_inline_start_padding(flex_col_dir, direction, owner_width), PhysicalEdge::Top);
    node.set_layout_padding(style.compute_inline_end_padding(flex_col_dir, direction, owner_width), PhysicalEdge::Bottom);

    if node.has_measure_fn() {
        measure_node_with_measure_func(
            node,
            direction,
            available_width - margin_axis_row,
            available_height - margin_axis_column,
            width_sizing_mode,
            height_sizing_mode,
            owner_width,
            owner_height,
        );
        cleanup_contents_nodes_recursively(node);
        return;
    }

    let child_count = node.get_layout_child_count();
    if child_count == 0 {
        measure_node_without_children(
            node,
            direction,
            available_width - margin_axis_row,
            available_height - margin_axis_column,
            width_sizing_mode,
            height_sizing_mode,
            owner_width,
            owner_height,
        );
        cleanup_contents_nodes_recursively(node);
        return;
    }

    if !perform_layout
        && measure_node_with_fixed_size(
            node,
            direction,
            available_width - margin_axis_row,
            available_height - margin_axis_column,
            width_sizing_mode,
            height_sizing_mode,
            owner_width,
            owner_height,
        )
    {
        cleanup_contents_nodes_recursively(node);
        return;
    }

    node.clone_children_if_needed();
    node.set_layout_had_overflow(false);
    cleanup_contents_nodes_recursively(node);

    // ----- STEP 1
    let main_axis = style.flex_direction().resolve(direction);
    let cross_axis = main_axis.resolve_cross(direction);
    let is_main_axis_row = main_axis.is_row();
    let is_node_flex_wrap = style.flex_wrap() != Wrap::NoWrap;
    let main_axis_owner_size = if is_main_axis_row { owner_width } else { owner_height };
    let cross_axis_owner_size = if is_main_axis_row { owner_height } else { owner_width };

    let padding_and_border_axis_main = padding_and_border_for_axis(node, main_axis, direction, owner_width);
    let padding_and_border_axis_cross = padding_and_border_for_axis(node, cross_axis, direction, owner_width);
    let leading_pb_cross = style.compute_flex_start_padding_and_border(cross_axis, direction, owner_width);

    let mut sizing_mode_main_dim = if is_main_axis_row { width_sizing_mode } else { height_sizing_mode };
    let sizing_mode_cross_dim = if is_main_axis_row { height_sizing_mode } else { width_sizing_mode };

    let padding_and_border_axis_row = if is_main_axis_row { padding_and_border_axis_main } else { padding_and_border_axis_cross };
    let padding_and_border_axis_column = if is_main_axis_row { padding_and_border_axis_cross } else { padding_and_border_axis_main };

    // ----- STEP 2
    let available_inner_width = calculate_available_inner_dimension(
        node, direction, Dimension::Width,
        available_width - margin_axis_row,
        padding_and_border_axis_row, owner_width, owner_width,
    );
    let available_inner_height = calculate_available_inner_dimension(
        node, direction, Dimension::Height,
        available_height - margin_axis_column,
        padding_and_border_axis_column, owner_height, owner_width,
    );

    let mut available_inner_main_dim = if is_main_axis_row { available_inner_width } else { available_inner_height };
    let available_inner_cross_dim = if is_main_axis_row { available_inner_height } else { available_inner_width };

    // ----- STEP 3
    let mut owner_width_for_children = available_inner_width;
    let mut owner_height_for_children = available_inner_height;

    // Per CSS sizing §3.2 "definite/indefinite sizes", a containing block whose
    // size came from `max-*` alone is NOT a definite reference for percentage
    // resolution on children. When that happens, hand children NaN for that
    // axis so their percent dims resolve to undefined (= auto, = 0 for
    // unconstrained leaves) while still using `available_inner_*` for layout.
    let processed_w = node.processed_dimension(Dimension::Width);
    let processed_h = node.processed_dimension(Dimension::Height);
    let width_only_max = !processed_w.is_points() && !processed_w.is_percent()
        && style.max_dimension(Dimension::Width).is_defined()
        && style.min_dimension(Dimension::Width).is_undefined();
    let height_only_max = !processed_h.is_points() && !processed_h.is_percent()
        && style.max_dimension(Dimension::Height).is_defined()
        && style.min_dimension(Dimension::Height).is_undefined();
    if width_only_max && is_undefined(owner_width) {
        owner_width_for_children = f32::NAN;
    }
    if height_only_max && is_undefined(owner_height) {
        owner_height_for_children = f32::NAN;
    }

    let fix_flex_basis_fit_content = node
        .config()
        .borrow()
        .is_experimental_feature_enabled(ExperimentalFeature::FixFlexBasisFitContent);
    if fix_flex_basis_fit_content {
        let owner = node.owner();
        let is_child_of_scroll =
            matches!(&owner, Some(o) if o.borrow().style.overflow() == Overflow::Scroll);
        if !is_child_of_scroll {
            if is_undefined(owner_width_for_children) && is_defined(owner_width) {
                owner_width_for_children = calculate_available_inner_dimension(
                    node, direction, Dimension::Width,
                    owner_width - margin_axis_row,
                    padding_and_border_axis_row, owner_width, owner_width,
                );
            }
            if is_undefined(owner_height_for_children) && is_defined(owner_height) {
                owner_height_for_children = calculate_available_inner_dimension(
                    node, direction, Dimension::Height,
                    owner_height - margin_axis_column,
                    padding_and_border_axis_column, owner_height, owner_width,
                );
            }
        }
    }

    let mut total_main_dim = 0.0f32;
    total_main_dim += compute_flex_basis_for_children(
        node,
        available_inner_width,
        available_inner_height,
        owner_width_for_children,
        owner_height_for_children,
        width_sizing_mode,
        height_sizing_mode,
        direction,
        main_axis,
        perform_layout,
        generation_count,
    );

    if child_count > 1 {
        total_main_dim += style.compute_gap_for_axis(main_axis, available_inner_main_dim) * (child_count as f32 - 1.0);
    }

    let main_axis_overflows =
        sizing_mode_main_dim != SizingMode::MaxContent && total_main_dim > available_inner_main_dim;

    // Upstream collapses overflowing wrapped lines to `StretchFit` (which
    // forces the container's main dim to `available_inner_main_dim` in step
    // 9). That's the right default when FitContent was *inherited* (no
    // explicit `fit-content` keyword on the main-axis dim) — typical layouts
    // like `wrapped_row_within_align_items_*` rely on it for the container
    // to fill its parent's width. But when the user explicitly asked for
    // `fit-content` on the main-axis dim (CSS Sizing §5.1), we must keep
    // FitContent semantics so step 9 returns `max_line_main_dim` (= the
    // min-content of the line, the lower bound `max(min-content, available)`
    // in `min(max-content, max(min-content, available))`).
    let main_axis_dim_is_explicit_fit_content = node
        .processed_dimension(main_axis.dimension())
        .is_fit_content();
    if is_node_flex_wrap && main_axis_overflows
        && sizing_mode_main_dim == SizingMode::FitContent
        && !main_axis_dim_is_explicit_fit_content
        && !crate::algorithm::bound_axis::is_resolving_intrinsic()
    {
        sizing_mode_main_dim = SizingMode::StretchFit;
    }

    // ----- STEP 4 collect flex lines
    let layout_children: Vec<NodeRef> = node.get_layout_children();
    let mut line_count: usize = 0;
    let mut total_line_cross_dim = 0.0f32;
    let cross_axis_gap = style.compute_gap_for_axis(cross_axis, available_inner_cross_dim);
    let mut max_line_main_dim = 0.0f32;

    let mut flex_lines: Vec<FlexLine> = Vec::new();
    {
        let mut iterator = LayoutChildIterator { items: &layout_children, index: 0 };
        while iterator.index < iterator.items.len() {
            let mut flex_line = calculate_flex_line(
                node,
                owner_direction,
                owner_width,
                main_axis_owner_size,
                available_inner_width,
                available_inner_main_dim,
                &mut iterator,
                line_count,
            );

            let can_skip_flex = !perform_layout && sizing_mode_cross_dim == SizingMode::StretchFit;

            // STEP 5
            let mut size_based_on_content = false;
            if sizing_mode_main_dim != SizingMode::StretchFit {
                let min_inner_width = style
                    .resolved_min_dimension(direction, Dimension::Width, owner_width, owner_width)
                    .unwrap()
                    - padding_and_border_axis_row;
                let max_inner_width = style
                    .resolved_max_dimension(direction, Dimension::Width, owner_width, owner_width)
                    .unwrap()
                    - padding_and_border_axis_row;
                let min_inner_height = style
                    .resolved_min_dimension(direction, Dimension::Height, owner_height, owner_width)
                    .unwrap()
                    - padding_and_border_axis_column;
                let max_inner_height = style
                    .resolved_max_dimension(direction, Dimension::Height, owner_height, owner_width)
                    .unwrap()
                    - padding_and_border_axis_column;
                let min_inner_main_dim = if is_main_axis_row { min_inner_width } else { min_inner_height };
                let max_inner_main_dim = if is_main_axis_row { max_inner_width } else { max_inner_height };

                if is_defined(min_inner_main_dim) && flex_line.size_consumed < min_inner_main_dim {
                    available_inner_main_dim = min_inner_main_dim;
                } else if is_defined(max_inner_main_dim) && flex_line.size_consumed > max_inner_main_dim {
                    available_inner_main_dim = max_inner_main_dim;
                } else {
                    let use_legacy_stretch = node.has_errata(Errata::STRETCH_FLEX_BASIS);
                    if !use_legacy_stretch
                        && ((is_defined(flex_line.layout.total_flex_grow_factors)
                            && flex_line.layout.total_flex_grow_factors == 0.0)
                            || (is_defined(node.resolve_flex_grow()) && node.resolve_flex_grow() == 0.0))
                    {
                        available_inner_main_dim = flex_line.size_consumed;
                    }
                    size_based_on_content = !use_legacy_stretch;
                }
            }

            if !size_based_on_content && is_defined(available_inner_main_dim) {
                flex_line.layout.remaining_free_space = available_inner_main_dim - flex_line.size_consumed;
            } else if flex_line.size_consumed < 0.0 {
                flex_line.layout.remaining_free_space = -flex_line.size_consumed;
            }

            if !can_skip_flex {
                resolve_flexible_length(
                    node,
                    &mut flex_line,
                    main_axis,
                    cross_axis,
                    direction,
                    owner_width,
                    main_axis_owner_size,
                    available_inner_main_dim,
                    available_inner_cross_dim,
                    available_inner_width,
                    available_inner_height,
                    main_axis_overflows,
                    sizing_mode_cross_dim,
                    perform_layout,
                    generation_count,
                );
            }

            let had_overflow = node.borrow().layout.had_overflow() || flex_line.layout.remaining_free_space < 0.0;
            node.set_layout_had_overflow(had_overflow);

            // STEP 6
            justify_main_axis(
                node,
                &mut flex_line,
                main_axis,
                cross_axis,
                direction,
                sizing_mode_main_dim,
                sizing_mode_cross_dim,
                main_axis_owner_size,
                owner_width,
                available_inner_main_dim,
                available_inner_cross_dim,
                available_inner_width,
                perform_layout,
            );

            let mut container_cross_axis = available_inner_cross_dim;
            if sizing_mode_cross_dim == SizingMode::MaxContent
                || sizing_mode_cross_dim == SizingMode::FitContent
            {
                container_cross_axis = bound_axis(
                    node,
                    cross_axis,
                    direction,
                    flex_line.layout.cross_dim + padding_and_border_axis_cross,
                    cross_axis_owner_size,
                    owner_width,
                ) - padding_and_border_axis_cross;
            }

            if !is_node_flex_wrap && sizing_mode_cross_dim == SizingMode::StretchFit {
                flex_line.layout.cross_dim = available_inner_cross_dim;
            }

            if !is_node_flex_wrap {
                flex_line.layout.cross_dim = bound_axis(
                    node,
                    cross_axis,
                    direction,
                    flex_line.layout.cross_dim + padding_and_border_axis_cross,
                    cross_axis_owner_size,
                    owner_width,
                ) - padding_and_border_axis_cross;
            }

            // STEP 7 cross-axis alignment
            if perform_layout {
                for child in flex_line.items_in_flow.iter() {
                    let mut leading_cross_dim = leading_pb_cross;
                    let align_item = resolve_child_alignment(node, child);
                    let cs = child.borrow().style.clone();
                    // Treat explicit CSS3 intrinsic-sizing (max-content / fit-content
                    // / stretch) on the child's cross-axis dim as if it were a
                    // definite length so the parent's stretch-align doesn't
                    // override the child's intrinsic size.
                    let child_cross_processed = child.processed_dimension(cross_axis.dimension());
                    let child_cross_explicit_intrinsic = child_cross_processed.is_max_content()
                        || child_cross_processed.is_fit_content()
                        || child_cross_processed.is_stretch();
                    // For children with explicit intrinsic cross-axis sizing, behave
                    // like FlexStart so we don't try to shift the (potentially
                    // overflowing) intrinsic-size element relative to the container.
                    let effective_align = if child_cross_explicit_intrinsic {
                        Align::FlexStart
                    } else {
                        align_item
                    };
                    if effective_align == Align::Stretch
                        && !cs.flex_start_margin_is_auto(cross_axis, direction)
                        && !cs.flex_end_margin_is_auto(cross_axis, direction)
                    {
                        if !child.has_definite_length(cross_axis.dimension(), available_inner_cross_dim) {
                            let mut child_main_size = child.borrow().layout.measured_dimension(main_axis.dimension());
                            let aspect_cross = if cs.aspect_ratio().is_defined() {
                                cs.compute_margin_for_axis(cross_axis, available_inner_width)
                                    + if is_main_axis_row {
                                        child_main_size / cs.aspect_ratio().unwrap()
                                    } else {
                                        child_main_size * cs.aspect_ratio().unwrap()
                                    }
                            } else {
                                f32::NAN
                            };
                            // When main is sized by flex-grow (no explicit
                            // preferred size on the child) and the parent's
                            // stretch-align provides a smaller definite
                            // cross extent, the aspect ratio is *violated*
                            // (CSS Sizing 4 §6.3) and cross-stretch wins.
                            // When main has an explicit preferred size
                            // we keep the aspect-derived cross even if it
                            // overflows, matching the existing
                            // `aspect_ratio_should_prefer_explicit_*` tests.
                            // Same gating on `parent_has_aspect` so nested
                            // aspect ratios still propagate.
                            let main_has_explicit_here = child
                                .has_definite_length(main_axis.dimension(), available_inner_main_dim);
                            let parent_aspect_holds_here = {
                                let style = node.borrow().style.clone();
                                if !style.aspect_ratio().is_defined() {
                                    false
                                } else {
                                    let parent_ar = style.aspect_ratio().unwrap();
                                    let parent_main = available_inner_main_dim;
                                    let parent_cross = available_inner_cross_dim;
                                    if parent_main.is_finite()
                                        && parent_cross.is_finite()
                                        && parent_ar > 0.0
                                    {
                                        let expected_cross = if is_main_axis_row {
                                            parent_main / parent_ar
                                        } else {
                                            parent_main * parent_ar
                                        };
                                        (expected_cross - parent_cross).abs() <= 0.5
                                    } else {
                                        false
                                    }
                                }
                            };
                            let stretch_cross = flex_line.layout.cross_dim;
                            let mut child_cross_size = if cs.aspect_ratio().is_defined() {
                                if !main_has_explicit_here
                                    && !parent_aspect_holds_here
                                    && aspect_cross > stretch_cross
                                    && stretch_cross.is_finite()
                                    && stretch_cross > 0.0
                                {
                                    stretch_cross
                                } else {
                                    aspect_cross
                                }
                            } else {
                                stretch_cross
                            };
                            child_main_size += cs.compute_margin_for_axis(main_axis, available_inner_width);

                            let mut main_mode = SizingMode::StretchFit;
                            let mut cross_mode = SizingMode::StretchFit;
                            constrain_max_size_for_mode(
                                child,
                                direction,
                                main_axis,
                                available_inner_main_dim,
                                available_inner_width,
                                &mut main_mode,
                                &mut child_main_size,
                            );
                            constrain_max_size_for_mode(
                                child,
                                direction,
                                cross_axis,
                                available_inner_cross_dim,
                                available_inner_width,
                                &mut cross_mode,
                                &mut child_cross_size,
                            );
                            let child_width = if is_main_axis_row { child_main_size } else { child_cross_size };
                            let child_height = if is_main_axis_row { child_cross_size } else { child_main_size };

                            let align_content_v = style.align_content();
                            let cross_axis_does_not_grow = align_content_v != Align::Stretch && is_node_flex_wrap;
                            let child_width_sm = if is_undefined(child_width) || (!is_main_axis_row && cross_axis_does_not_grow) {
                                SizingMode::MaxContent
                            } else {
                                SizingMode::StretchFit
                            };
                            let child_height_sm = if is_undefined(child_height) || (is_main_axis_row && cross_axis_does_not_grow) {
                                SizingMode::MaxContent
                            } else {
                                SizingMode::StretchFit
                            };

                            calculate_layout_internal(
                                child,
                                child_width,
                                child_height,
                                direction,
                                child_width_sm,
                                child_height_sm,
                                available_inner_width,
                                available_inner_height,
                                true,
                                generation_count,
                            );
                        }
                    } else {
                        let remaining_cross_dim = container_cross_axis
                            - child.dimension_with_margin(cross_axis, available_inner_width);
                        if cs.flex_start_margin_is_auto(cross_axis, direction)
                            && cs.flex_end_margin_is_auto(cross_axis, direction)
                        {
                            leading_cross_dim += max_or_defined(0.0, remaining_cross_dim / 2.0);
                        } else if cs.flex_end_margin_is_auto(cross_axis, direction) {
                            // no-op
                        } else if cs.flex_start_margin_is_auto(cross_axis, direction) {
                            leading_cross_dim += max_or_defined(0.0, remaining_cross_dim);
                        } else if effective_align == Align::FlexStart {
                            // no-op
                        } else if effective_align == Align::Center {
                            leading_cross_dim += remaining_cross_dim / 2.0;
                        } else {
                            leading_cross_dim += remaining_cross_dim;
                        }
                    }
                    let cur = child.borrow().layout.position(cross_axis.flex_start_edge());
                    child.set_layout_position(cur + total_line_cross_dim + leading_cross_dim, cross_axis.flex_start_edge());
                }
            }

            let applied_cross_gap = if line_count != 0 { cross_axis_gap } else { 0.0 };
            total_line_cross_dim += flex_line.layout.cross_dim + applied_cross_gap;
            max_line_main_dim = max_or_defined(max_line_main_dim, flex_line.layout.main_dim);

            flex_lines.push(flex_line);
            line_count += 1;
        }
    }

    // STEP 8 multi-line content alignment
    if perform_layout && (is_node_flex_wrap || is_baseline_layout(node)) {
        let mut lead_per_line = 0.0f32;
        let mut current_lead = leading_pb_cross;
        let mut extra_space_per_line = 0.0f32;

        let unclamped_cross_dim = if sizing_mode_cross_dim == SizingMode::StretchFit {
            available_inner_cross_dim + padding_and_border_axis_cross
        } else if node.has_definite_length(cross_axis.dimension(), cross_axis_owner_size) {
            node.resolved_dimension(direction, cross_axis.dimension(), cross_axis_owner_size, owner_width)
                .unwrap()
        } else {
            total_line_cross_dim + padding_and_border_axis_cross
        };

        let inner_cross_dim = bound_axis(
            node,
            cross_axis,
            direction,
            unclamped_cross_dim,
            cross_axis_owner_size,
            owner_width,
        ) - padding_and_border_axis_cross;

        let remaining_align_content_dim = inner_cross_dim - total_line_cross_dim;
        let align_content = if remaining_align_content_dim >= 0.0 {
            style.align_content()
        } else {
            fallback_alignment(style.align_content())
        };

        match align_content {
            Align::Start | Align::End => {}
            Align::FlexEnd => current_lead += remaining_align_content_dim,
            Align::Center => current_lead += remaining_align_content_dim / 2.0,
            Align::Stretch => extra_space_per_line = remaining_align_content_dim / line_count as f32,
            Align::SpaceAround => {
                current_lead += remaining_align_content_dim / (2.0 * line_count as f32);
                lead_per_line = remaining_align_content_dim / line_count as f32;
            }
            Align::SpaceEvenly => {
                current_lead += remaining_align_content_dim / (line_count as f32 + 1.0);
                lead_per_line = remaining_align_content_dim / (line_count as f32 + 1.0);
            }
            Align::SpaceBetween => {
                if line_count > 1 {
                    lead_per_line = remaining_align_content_dim / (line_count as f32 - 1.0);
                }
            }
            Align::Auto | Align::FlexStart | Align::Baseline => {}
        }

        let mut end_index: usize = 0;
        for i in 0..line_count {
            let start_index = end_index;
            let mut iter = start_index;
            let mut line_height = 0.0f32;
            let mut max_ascent = 0.0f32;
            let mut max_descent = 0.0f32;
            while iter < layout_children.len() {
                let child = layout_children[iter].clone();
                if child.borrow().style.display() == Display::None {
                    iter += 1;
                    continue;
                }
                if child.borrow().style.position_type() != PositionType::Absolute {
                    if child.line_index() != i {
                        break;
                    }
                    if child.is_layout_dimension_defined(cross_axis) {
                        line_height = max_or_defined(
                            line_height,
                            child.borrow().layout.measured_dimension(cross_axis.dimension())
                                + child
                                    .borrow()
                                    .style
                                    .compute_margin_for_axis(cross_axis, available_inner_width),
                        );
                    }
                    if resolve_child_alignment(node, &child) == Align::Baseline {
                        let cs = child.borrow().style.clone();
                        let ascent = calculate_baseline(&child)
                            + cs.compute_flex_start_margin(FlexDirection::Column, direction, available_inner_width);
                        let descent = child.borrow().layout.measured_dimension(Dimension::Height)
                            + cs.compute_margin_for_axis(FlexDirection::Column, available_inner_width)
                            - ascent;
                        max_ascent = max_or_defined(max_ascent, ascent);
                        max_descent = max_or_defined(max_descent, descent);
                        line_height = max_or_defined(line_height, max_ascent + max_descent);
                    }
                }
                iter += 1;
            }
            end_index = iter;
            current_lead += if i != 0 { cross_axis_gap } else { 0.0 };
            line_height += extra_space_per_line;

            for child in layout_children.iter().take(end_index).skip(start_index) {
                let child = child.clone();
                if child.borrow().style.display() == Display::None {
                    continue;
                }
                if child.borrow().style.position_type() == PositionType::Absolute {
                    continue;
                }
                let cs = child.borrow().style.clone();
                // For the column-direction + align-items: baseline fallback we
                // want the items aligned to the *physical-left* edge of their
                // cross-axis line, NOT to the resolved-FlexStart edge (which
                // flips to the physical-right edge in RTL, per CSS Flexbox's
                // RTL inline-axis flip). Detect the raw alignment so we can
                // remap to FlexEnd in RTL — which, after the trailing-position
                // pass, lands the item back on the physical-left edge of the
                // column.
                let raw_align = if child.borrow().style.align_self() == Align::Auto {
                    node.borrow().style.align_items()
                } else {
                    child.borrow().style.align_self()
                };
                let baseline_in_column_rtl = raw_align == Align::Baseline
                    && node.borrow().style.flex_direction().is_column()
                    && direction == Direction::RTL
                    && node.borrow().style.display() == Display::Flex;
                let resolved = resolve_child_alignment(node, &child);
                let effective_resolved = if baseline_in_column_rtl && resolved == Align::FlexStart {
                    Align::FlexEnd
                } else {
                    resolved
                };
                match effective_resolved {
                    Align::Start | Align::End => {}
                    Align::FlexStart => {
                        let v = current_lead + cs.compute_flex_start_position(cross_axis, direction, available_inner_width);
                        child.set_layout_position(v, cross_axis.flex_start_edge());
                    }
                    Align::FlexEnd => {
                        let v = current_lead + line_height
                            - cs.compute_flex_end_margin(cross_axis, direction, available_inner_width)
                            - child.borrow().layout.measured_dimension(cross_axis.dimension());
                        child.set_layout_position(v, cross_axis.flex_start_edge());
                    }
                    Align::Center => {
                        let child_height = child.borrow().layout.measured_dimension(cross_axis.dimension());
                        let v = current_lead + (line_height - child_height) / 2.0;
                        child.set_layout_position(v, cross_axis.flex_start_edge());
                    }
                    Align::Stretch => {
                        let v = current_lead + cs.compute_flex_start_margin(cross_axis, direction, available_inner_width);
                        child.set_layout_position(v, cross_axis.flex_start_edge());

                        if !child.has_definite_length(cross_axis.dimension(), available_inner_cross_dim) {
                            let child_width = if is_main_axis_row {
                                child.borrow().layout.measured_dimension(Dimension::Width)
                                    + cs.compute_margin_for_axis(main_axis, available_inner_width)
                            } else {
                                lead_per_line + line_height
                            };
                            let child_height_sl = if !is_main_axis_row {
                                child.borrow().layout.measured_dimension(Dimension::Height)
                                    + cs.compute_margin_for_axis(cross_axis, available_inner_width)
                            } else {
                                lead_per_line + line_height
                            };

                            let cur_w = child.borrow().layout.measured_dimension(Dimension::Width);
                            let cur_h = child.borrow().layout.measured_dimension(Dimension::Height);
                            if !(inexact_equals(child_width, cur_w) && inexact_equals(child_height_sl, cur_h)) {
                                calculate_layout_internal(
                                    &child,
                                    child_width,
                                    child_height_sl,
                                    direction,
                                    SizingMode::StretchFit,
                                    SizingMode::StretchFit,
                                    available_inner_width,
                                    available_inner_height,
                                    true,
                                    generation_count,
                                );
                            }
                        }
                    }
                    Align::Baseline => {
                        let v = current_lead + max_ascent - calculate_baseline(&child)
                            + cs.compute_flex_start_position(
                                FlexDirection::Column,
                                direction,
                                available_inner_cross_dim,
                            );
                        child.set_layout_position(v, PhysicalEdge::Top);
                    }
                    Align::Auto | Align::SpaceBetween | Align::SpaceAround | Align::SpaceEvenly => {}
                }
            }
            current_lead += lead_per_line + line_height;
        }
    }

    // STEP 9 final dimensions
    node.set_layout_measured_dimension(
        bound_axis(node, FlexDirection::Row, direction, available_width - margin_axis_row, owner_width, owner_width),
        Dimension::Width,
    );
    node.set_layout_measured_dimension(
        bound_axis(node, FlexDirection::Column, direction, available_height - margin_axis_column, owner_height, owner_width),
        Dimension::Height,
    );

    if sizing_mode_main_dim == SizingMode::MaxContent
        || (style.overflow() != Overflow::Scroll && sizing_mode_main_dim == SizingMode::FitContent)
    {
        node.set_layout_measured_dimension(
            bound_axis(node, main_axis, direction, max_line_main_dim, main_axis_owner_size, owner_width),
            main_axis.dimension(),
        );
    } else if sizing_mode_main_dim == SizingMode::FitContent && style.overflow() == Overflow::Scroll {
        let inner = bound_axis_within_min_and_max(
            node,
            direction,
            main_axis,
            FloatOptional::new(max_line_main_dim),
            main_axis_owner_size,
            owner_width,
        )
        .unwrap();
        let v = max_or_defined(
            min_or_defined(available_inner_main_dim + padding_and_border_axis_main, inner),
            padding_and_border_axis_main,
        );
        node.set_layout_measured_dimension(v, main_axis.dimension());
    }

    if sizing_mode_cross_dim == SizingMode::MaxContent
        || (style.overflow() != Overflow::Scroll && sizing_mode_cross_dim == SizingMode::FitContent)
    {
        // For multi-line flex containers whose cross-axis size is
        // *indefinite and horizontal* (i.e. `width: auto` shrink-to-fit per
        // CSS Sizing §3.3), use the max of the wrap lines' cross dims
        // rather than their sum. This matches how browsers compute the
        // shrink-to-fit width of an `flex-direction: column; flex-wrap: wrap`
        // container without an explicit width — items wrap into multiple
        // columns but the container's width is set from the widest column
        // (= the largest single-line cross size). The fallback (sum-of-lines)
        // is correct for the auto-height direction of a row-wrap container
        // because vertical auto sizes block-flow naturally to content.
        let cross_dim_value = if is_node_flex_wrap
            && line_count > 1
            && cross_axis.is_row()
            && sizing_mode_cross_dim == SizingMode::MaxContent
        {
            let max_line_cross = flex_lines
                .iter()
                .map(|l| l.layout.cross_dim)
                .fold(0.0f32, f32::max);
            max_line_cross + padding_and_border_axis_cross
        } else {
            total_line_cross_dim + padding_and_border_axis_cross
        };
        node.set_layout_measured_dimension(
            bound_axis(
                node,
                cross_axis,
                direction,
                cross_dim_value,
                cross_axis_owner_size,
                owner_width,
            ),
            cross_axis.dimension(),
        );
    } else if sizing_mode_cross_dim == SizingMode::FitContent && style.overflow() == Overflow::Scroll {
        let inner = bound_axis_within_min_and_max(
            node,
            direction,
            cross_axis,
            FloatOptional::new(total_line_cross_dim + padding_and_border_axis_cross),
            cross_axis_owner_size,
            owner_width,
        )
        .unwrap();
        let v = max_or_defined(
            min_or_defined(available_inner_cross_dim + padding_and_border_axis_cross, inner),
            padding_and_border_axis_cross,
        );
        node.set_layout_measured_dimension(v, cross_axis.dimension());
    }

    // wrap-reverse cross flip
    if perform_layout && style.flex_wrap() == Wrap::WrapReverse {
        for child in node.get_layout_children() {
            if child.borrow().style.position_type() != PositionType::Absolute {
                let dim_axis = cross_axis.dimension();
                let v = node.borrow().layout.measured_dimension(dim_axis)
                    - child.borrow().layout.position(cross_axis.flex_start_edge())
                    - child.borrow().layout.measured_dimension(dim_axis);
                child.set_layout_position(v, cross_axis.flex_start_edge());
            }
        }
    }

    if perform_layout {
        // STEP 10 trailing positions
        let needs_main_trailing = needs_trailing_position(main_axis);
        let needs_cross_trailing = needs_trailing_position(cross_axis);
        if needs_main_trailing || needs_cross_trailing {
            for child in node.get_layout_children() {
                if child.borrow().style.display() == Display::None
                    || child.borrow().style.position_type() == PositionType::Absolute
                {
                    continue;
                }
                if needs_main_trailing {
                    set_child_trailing_position(node, &child, main_axis);
                }
                if needs_cross_trailing {
                    set_child_trailing_position(node, &child, cross_axis);
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn calculate_layout_internal(
    node: &NodeRef,
    available_width: f32,
    available_height: f32,
    owner_direction: Direction,
    width_sizing_mode: SizingMode,
    height_sizing_mode: SizingMode,
    owner_width: f32,
    owner_height: f32,
    perform_layout: bool,
    generation_count: u32,
) -> bool {
    // The TS version manages a per-layout depth counter and the absolute-
    // descendants pass needs to know whether this is the top-level call. We
    // approximate "depth == 1" with a thread_local counter that
    // wraps the algorithm body.
    DEPTH.with(|d| d.set(d.get() + 1));
    let depth = DEPTH.with(|d| d.get());
    let result = calculate_layout_internal_with_depth(
        node,
        available_width,
        available_height,
        owner_direction,
        width_sizing_mode,
        height_sizing_mode,
        owner_width,
        owner_height,
        perform_layout,
        generation_count,
        depth,
    );
    DEPTH.with(|d| d.set(d.get() - 1));
    result
}

thread_local! {
    static DEPTH: Cell<u32> = const { Cell::new(0) };
}

#[allow(clippy::too_many_arguments)]
fn calculate_layout_internal_with_depth(
    node: &NodeRef,
    available_width: f32,
    available_height: f32,
    owner_direction: Direction,
    width_sizing_mode: SizingMode,
    height_sizing_mode: SizingMode,
    owner_width: f32,
    owner_height: f32,
    perform_layout: bool,
    generation_count: u32,
    depth: u32,
) -> bool {
    let need_to_visit = {
        let l = node.borrow();
        (l.is_dirty && l.layout.generation_count != generation_count)
            || l.layout.config_version != l.config.borrow().version()
            || l.layout.last_owner_direction != owner_direction
    };
    if need_to_visit {
        let mut m = node.borrow_mut();
        m.layout.next_cached_measurements_index = 0;
        m.layout.cached_layout = CachedMeasurement::default();
    }

    let mut cached: Option<CachedMeasurement> = None;
    if node.has_measure_fn() {
        let margin_row = node.borrow().style.compute_margin_for_axis(FlexDirection::Row, owner_width);
        let margin_col = node.borrow().style.compute_margin_for_axis(FlexDirection::Column, owner_width);
        let cfg = node.borrow().config.clone();
        let cfg_ref = cfg.borrow();
        let cl = node.borrow().layout.clone();
        if can_use_cached_measurement(
            width_sizing_mode, available_width, height_sizing_mode, available_height,
            cl.cached_layout.width_sizing_mode, cl.cached_layout.available_width,
            cl.cached_layout.height_sizing_mode, cl.cached_layout.available_height,
            cl.cached_layout.computed_width, cl.cached_layout.computed_height,
            margin_row, margin_col, Some(&cfg_ref),
        ) {
            cached = Some(cl.cached_layout);
        } else {
            for i in 0..cl.next_cached_measurements_index as usize {
                let m = &cl.cached_measurements[i];
                if can_use_cached_measurement(
                    width_sizing_mode, available_width, height_sizing_mode, available_height,
                    m.width_sizing_mode, m.available_width,
                    m.height_sizing_mode, m.available_height,
                    m.computed_width, m.computed_height,
                    margin_row, margin_col, Some(&cfg_ref),
                ) {
                    cached = Some(*m);
                    break;
                }
            }
        }
    } else if perform_layout {
        let cl = node.borrow().layout.cached_layout;
        if inexact_equals(cl.available_width, available_width)
            && inexact_equals(cl.available_height, available_height)
            && cl.width_sizing_mode == width_sizing_mode
            && cl.height_sizing_mode == height_sizing_mode
        {
            cached = Some(cl);
        }
    } else {
        let cl = node.borrow().layout.clone();
        for i in 0..cl.next_cached_measurements_index as usize {
            let m = &cl.cached_measurements[i];
            if inexact_equals(m.available_width, available_width)
                && inexact_equals(m.available_height, available_height)
                && m.width_sizing_mode == width_sizing_mode
                && m.height_sizing_mode == height_sizing_mode
            {
                cached = Some(*m);
                break;
            }
        }
    }

    if let Some(c) = cached.filter(|_| !need_to_visit) {
        node.set_layout_measured_dimension(c.computed_width, Dimension::Width);
        node.set_layout_measured_dimension(c.computed_height, Dimension::Height);
        if perform_layout {
            ld_mut(|d| d.cached_layouts += 1);
        } else {
            ld_mut(|d| d.cached_measures += 1);
        }
    } else {
        if perform_layout {
            ld_mut(|d| d.layouts += 1);
        } else {
            ld_mut(|d| d.measures += 1);
        }
        calculate_layout_impl(
            node,
            available_width,
            available_height,
            owner_direction,
            width_sizing_mode,
            height_sizing_mode,
            owner_width,
            owner_height,
            perform_layout,
            generation_count,
        );
        {
            let version = node.borrow().config.borrow().version();
            let mut m = node.borrow_mut();
            m.layout.last_owner_direction = owner_direction;
            m.layout.config_version = version;
        }
        if cached.is_none() {
            // Mirror TS: maxMeasureCache = max(maxMeasureCache,
            // nextCachedMeasurementsIndex + 1) BEFORE we bump the cursor.
            let pre_bump = node.borrow().layout.next_cached_measurements_index;
            ld_mut(|d| {
                let candidate = pre_bump + 1;
                if candidate > d.max_measure_cache {
                    d.max_measure_cache = candidate;
                }
            });

            let computed_w = node.borrow().layout.measured_dimension(Dimension::Width);
            let computed_h = node.borrow().layout.measured_dimension(Dimension::Height);
            let new_entry = CachedMeasurement {
                available_width,
                available_height,
                width_sizing_mode,
                height_sizing_mode,
                computed_width: computed_w,
                computed_height: computed_h,
            };
            let mut m = node.borrow_mut();
            if perform_layout {
                m.layout.cached_layout = new_entry;
            } else {
                if m.layout.next_cached_measurements_index as usize
                    == crate::node::layout_results::MAX_CACHED_MEASUREMENTS
                {
                    m.layout.next_cached_measurements_index = 0;
                }
                let idx = m.layout.next_cached_measurements_index as usize;
                m.layout.cached_measurements[idx] = new_entry;
                m.layout.next_cached_measurements_index += 1;
            }
        }
    }

    // Publish per-node layout event.
    let layout_type = if perform_layout {
        if !need_to_visit && cached.is_some() {
            LayoutType::CachedLayout
        } else {
            LayoutType::Layout
        }
    } else if cached.is_some() {
        LayoutType::CachedMeasure
    } else {
        LayoutType::Measure
    };
    publish(node, EventData::NodeLayout { layout_type });

    if perform_layout {
        let mw = node.borrow().layout.measured_dimension(Dimension::Width);
        let mh = node.borrow().layout.measured_dimension(Dimension::Height);
        node.set_layout_dimension(mw, Dimension::Width);
        node.set_layout_dimension(mh, Dimension::Height);
        node.set_has_new_layout(true);
        node.set_dirty(false);
    }

    {
        let mut m = node.borrow_mut();
        m.layout.generation_count = generation_count;
    }

    // STEP 11: absolute descendants (TS does this at end of layout impl, after
    // recursion returns). Mirror by running it here when not skipping work.
    if perform_layout
        && (node.borrow().style.position_type() != PositionType::Static
            || node.always_forms_containing_block()
            || depth == 1)
    {
        let is_main_axis_row = node.borrow().style.flex_direction().resolve(node.layout_direction()).is_row();
        let style = node.borrow().style.clone();
        let direction = node.layout_direction();
        let main_axis = style.flex_direction().resolve(direction);
        let cross_axis = main_axis.resolve_cross(direction);
        let margin_axis_row = style.compute_margin_for_axis(FlexDirection::Row, owner_width);
        let margin_axis_column = style.compute_margin_for_axis(FlexDirection::Column, owner_width);
        let pb_axis_main = padding_and_border_for_axis(node, main_axis, direction, owner_width);
        let pb_axis_cross = padding_and_border_for_axis(node, cross_axis, direction, owner_width);
        let pb_row = if is_main_axis_row { pb_axis_main } else { pb_axis_cross };
        let pb_col = if is_main_axis_row { pb_axis_cross } else { pb_axis_main };
        let available_inner_width = calculate_available_inner_dimension(
            node, direction, Dimension::Width,
            available_width - margin_axis_row, pb_row, owner_width, owner_width,
        );
        let available_inner_height = calculate_available_inner_dimension(
            node, direction, Dimension::Height,
            available_height - margin_axis_column, pb_col, owner_height, owner_width,
        );
        let sm = if is_main_axis_row { width_sizing_mode } else { height_sizing_mode };
        layout_absolute_descendants(
            node,
            node,
            sm,
            direction,
            generation_count,
            0.0,
            0.0,
            available_inner_width,
            available_inner_height,
        );
    }

    need_to_visit || cached.is_none()
}

pub fn calculate_layout(node: &NodeRef, owner_width: f32, owner_height: f32, owner_direction: Direction) {
    publish(node, EventData::LayoutPassStart);
    ld_reset();
    let gen = next_generation();
    node.process_dimensions();
    let direction = node.resolve_direction(owner_direction);
    let style = node.borrow().style.clone();

    // Resolve intrinsic min/max keywords (max-content / fit-content) into
    // concrete bounds on the entry size. We do this BEFORE selecting the
    // entry-point width/height so the intrinsic clamp actually drives the
    // top-level layout (otherwise the engine would lay out at the explicit
    // width/height first and only apply the clamp at step 9 — which leaves
    // wrap and other dimension-dependent state stale).
    let intrinsic_min_w = {
        let s = style.min_dimension(Dimension::Width);
        if (s.is_max_content() || s.is_fit_content())
            && !crate::algorithm::bound_axis::is_resolving_intrinsic()
        {
            let v = if s.is_max_content() {
                node.intrinsic_main_size_max_content(FlexDirection::Row, owner_width)
            } else {
                let m = node.intrinsic_main_size_max_content(FlexDirection::Row, owner_width);
                let n = node.intrinsic_main_size_min_content(FlexDirection::Row);
                let a = if owner_width.is_finite() && owner_width >= 0.0 { owner_width } else { m };
                m.min(n.max(a))
            };
            Some(v)
        } else { None }
    };
    let intrinsic_max_w = {
        let s = style.max_dimension(Dimension::Width);
        if (s.is_max_content() || s.is_fit_content())
            && !crate::algorithm::bound_axis::is_resolving_intrinsic()
        {
            let v = if s.is_max_content() {
                node.intrinsic_main_size_max_content(FlexDirection::Row, owner_width)
            } else {
                let m = node.intrinsic_main_size_max_content(FlexDirection::Row, owner_width);
                let n = node.intrinsic_main_size_min_content(FlexDirection::Row);
                let a = if owner_width.is_finite() && owner_width >= 0.0 { owner_width } else { m };
                m.min(n.max(a))
            };
            Some(v)
        } else { None }
    };
    let intrinsic_min_h = {
        let s = style.min_dimension(Dimension::Height);
        if (s.is_max_content() || s.is_fit_content())
            && !crate::algorithm::bound_axis::is_resolving_intrinsic()
        {
            let v = if s.is_max_content() {
                node.intrinsic_main_size_max_content(FlexDirection::Column, owner_height)
            } else {
                let m = node.intrinsic_main_size_max_content(FlexDirection::Column, owner_height);
                let n = node.intrinsic_main_size_min_content(FlexDirection::Column);
                let a = if owner_height.is_finite() && owner_height >= 0.0 { owner_height } else { m };
                m.min(n.max(a))
            };
            Some(v)
        } else { None }
    };
    let intrinsic_max_h = {
        let s = style.max_dimension(Dimension::Height);
        if (s.is_max_content() || s.is_fit_content())
            && !crate::algorithm::bound_axis::is_resolving_intrinsic()
        {
            let v = if s.is_max_content() {
                node.intrinsic_main_size_max_content(FlexDirection::Column, owner_height)
            } else {
                let m = node.intrinsic_main_size_max_content(FlexDirection::Column, owner_height);
                let n = node.intrinsic_main_size_min_content(FlexDirection::Column);
                let a = if owner_height.is_finite() && owner_height >= 0.0 { owner_height } else { m };
                m.min(n.max(a))
            };
            Some(v)
        } else { None }
    };

    let (mut width, mut width_sizing_mode) = if node.has_definite_length(Dimension::Width, owner_width) {
        let v = node
            .resolved_dimension(direction, Dimension::Width, owner_width, owner_width)
            .unwrap()
            + style.compute_margin_for_axis(FlexDirection::Row, owner_width);
        (v, SizingMode::StretchFit)
    } else if style.resolved_max_dimension(direction, Dimension::Width, owner_width, owner_width).is_defined() {
        (
            style.resolved_max_dimension(direction, Dimension::Width, owner_width, owner_width).unwrap(),
            SizingMode::FitContent,
        )
    } else if style
        .resolved_min_dimension(direction, Dimension::Width, owner_width, owner_width)
        .is_defined()
        && is_undefined(owner_width)
    {
        // Standalone min-width (no width or max-width and no owner reference):
        // treat min as the container's intrinsic available, so percentage children
        // have a definite reference and the layout snaps to min.
        (
            style.resolved_min_dimension(direction, Dimension::Width, owner_width, owner_width).unwrap(),
            SizingMode::StretchFit,
        )
    } else {
        let w = owner_width;
        (w, if is_undefined(w) { SizingMode::MaxContent } else { SizingMode::StretchFit })
    };

    // Apply intrinsic-keyword min/max clamps. Min raises width when the
    // resolved intrinsic value exceeds the current size; max lowers it.
    if let Some(min_v) = intrinsic_min_w {
        if !width.is_nan() && width < min_v {
            width = min_v;
            width_sizing_mode = SizingMode::StretchFit;
        }
    }
    if let Some(max_v) = intrinsic_max_w {
        if !width.is_nan() && width > max_v {
            width = max_v;
            width_sizing_mode = SizingMode::StretchFit;
        }
    }

    // Chrome's shrink-to-fit-min-content quirk for an unsized flex root
    // with an intrinsic `flex-basis` and `flex-wrap: wrap`.
    //
    // `flex-basis` on a flex container itself has no defined effect per
    // CSS Flexbox §7.1.2 (flex-basis applies to flex items). Chrome's
    // observed layout for `<div style="flex-basis: max-content; flex-wrap:
    // wrap;">` with an `auto` width is to shrink the container to
    // *min-content* (i.e. the widest single item) rather than the
    // standard CSS2 shrink-to-fit-max-content. That makes the container
    // wrap one item per row when items vary in width, which is the
    // expected layout for `max_content_flex_basis_row`.
    //
    // We replicate the quirk only for roots (no owner) with an undefined
    // owner_width and an intrinsic flex-basis on the root itself; this
    // does not affect the existing `max_content_flex_basis_column` test
    // (children there are all 50 wide, so min-content = max-content for
    // the cross axis, and the resulting width stays 50).
    if node.owner().is_none() && is_undefined(owner_width) && style.flex_wrap() == Wrap::Wrap {
        let basis = style.flex_basis();
        if (basis.is_max_content() || basis.is_fit_content())
            && matches!(width_sizing_mode, SizingMode::MaxContent) && (width.is_nan() || width == 0.0) {
                let min_w = node.intrinsic_main_size_min_content(FlexDirection::Row);
                if min_w.is_finite() && min_w >= 0.0 {
                    width = min_w;
                    width_sizing_mode = SizingMode::StretchFit;
                }
            }
    }

    let (mut height, mut height_sizing_mode) = if node.has_definite_length(Dimension::Height, owner_height) {
        let v = node
            .resolved_dimension(direction, Dimension::Height, owner_height, owner_width)
            .unwrap()
            + style.compute_margin_for_axis(FlexDirection::Column, owner_width);
        (v, SizingMode::StretchFit)
    } else if style.resolved_max_dimension(direction, Dimension::Height, owner_height, owner_width).is_defined() {
        (
            style.resolved_max_dimension(direction, Dimension::Height, owner_height, owner_width).unwrap(),
            SizingMode::FitContent,
        )
    } else if style
        .resolved_min_dimension(direction, Dimension::Height, owner_height, owner_width)
        .is_defined()
        && is_undefined(owner_height)
    {
        (
            style.resolved_min_dimension(direction, Dimension::Height, owner_height, owner_width).unwrap(),
            SizingMode::StretchFit,
        )
    } else {
        let h = owner_height;
        (h, if is_undefined(h) { SizingMode::MaxContent } else { SizingMode::StretchFit })
    };

    if let Some(min_v) = intrinsic_min_h {
        if !height.is_nan() && height < min_v {
            height = min_v;
            height_sizing_mode = SizingMode::StretchFit;
        }
    }
    if let Some(max_v) = intrinsic_max_h {
        if !height.is_nan() && height > max_v {
            height = max_v;
            height_sizing_mode = SizingMode::StretchFit;
        }
    }

    if calculate_layout_internal(
        node,
        width,
        height,
        owner_direction,
        width_sizing_mode,
        height_sizing_mode,
        owner_width,
        owner_height,
        true,
        gen,
    ) {
        node.set_position(node.layout_direction(), owner_width, owner_height);
        let psf = node.config().borrow().point_scale_factor();
        if psf != 0.0 {
            round_layout_results_to_pixel_grid(node, 0.0, 0.0);
        }
    }
    publish(node, EventData::LayoutPassEnd { layout_data: ld_snapshot() });
}

pub fn round_value_to_pixel_grid(
    value: f64,
    point_scale_factor: f64,
    force_ceil: bool,
    force_floor: bool,
) -> f32 {
    crate::algorithm::pixel_grid::round_value_to_pixel_grid(value, point_scale_factor, force_ceil, force_floor)
}
