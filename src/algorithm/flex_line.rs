//! Mirrors `yoga/algorithm/FlexLine.{h,cpp}`.

use crate::algorithm::bound_axis::bound_axis_within_min_and_max;
use crate::enums::{Direction, Display, FlexDirection, PositionType, Wrap};
use crate::node::NodeRef;

#[derive(Debug, Default, Clone)]
pub struct FlexLineRunningLayout {
    pub total_flex_grow_factors: f32,
    pub total_flex_shrink_scaled_factors: f32,
    pub remaining_free_space: f32,
    pub main_dim: f32,
    pub cross_dim: f32,
}

#[derive(Debug, Clone)]
pub struct FlexLine {
    pub items_in_flow: Vec<NodeRef>,
    pub size_consumed: f32,
    pub number_of_auto_margins: usize,
    pub layout: FlexLineRunningLayout,
}

/// Mutable iterator cursor used across `calculate_flex_line` calls.
pub struct LayoutChildIterator<'a> {
    pub items: &'a [NodeRef],
    pub index: usize,
}

pub fn calculate_flex_line(
    node: &NodeRef,
    owner_direction: Direction,
    owner_width: f32,
    main_axis_owner_size: f32,
    available_inner_width: f32,
    available_inner_main_dim: f32,
    iterator: &mut LayoutChildIterator,
    line_count: usize,
) -> FlexLine {
    let mut items_in_flow: Vec<NodeRef> = Vec::new();

    let mut size_consumed = 0.0f32;
    let mut total_flex_grow_factors = 0.0f32;
    let mut total_flex_shrink_scaled_factors = 0.0f32;
    let mut number_of_auto_margins: usize = 0;
    let mut first_element_in_line: Option<NodeRef> = None;

    let mut size_consumed_including_min_constraint = 0.0f32;
    let direction = node.resolve_direction(owner_direction);
    let main_axis = node.borrow().style.flex_direction().resolve(direction);
    let is_node_flex_wrap = node.borrow().style.flex_wrap() != Wrap::NoWrap;
    let gap = node
        .borrow()
        .style
        .compute_gap_for_axis(main_axis, available_inner_main_dim);

    while iterator.index < iterator.items.len() {
        let child = iterator.items[iterator.index].clone();
        let display = child.borrow().style.display();
        let pos_type = child.borrow().style.position_type();
        if display == Display::None || pos_type == PositionType::Absolute {
            iterator.index += 1;
            continue;
        }

        if first_element_in_line.is_none() {
            first_element_in_line = Some(child.clone());
        }

        let style = child.borrow().style.clone();
        if style.flex_start_margin_is_auto(main_axis, owner_direction) {
            number_of_auto_margins += 1;
        }
        if style.flex_end_margin_is_auto(main_axis, owner_direction) {
            number_of_auto_margins += 1;
        }

        child.set_line_index(line_count);
        let child_margin_main_axis = style.compute_margin_for_axis(main_axis, available_inner_width);
        let is_first =
            first_element_in_line.as_ref().map(|f| f == &child).unwrap_or(false);
        let child_leading_gap_main_axis = if is_first { 0.0 } else { gap };

        // Read the computed basis into a local first; the bound_axis call may
        // re-enter `node.borrow_mut()` (intrinsic-constraint resolution runs a
        // sub-layout), and holding the borrow across the call would panic.
        let computed_basis = child.borrow().layout.computed_flex_basis;
        let flex_basis_with_min_max = bound_axis_within_min_and_max(
            &child,
            direction,
            main_axis,
            computed_basis,
            main_axis_owner_size,
            owner_width,
        )
        .unwrap();

        // Match TS exactly: break when overflow AND wrap AND not empty. NaN
        // comparisons are all false so undefined main dim never triggers wrap.
        let would_overflow = (size_consumed_including_min_constraint
            + flex_basis_with_min_max
            + child_margin_main_axis
            + child_leading_gap_main_axis
            > available_inner_main_dim)
            && is_node_flex_wrap
            && !items_in_flow.is_empty();
        if would_overflow {
            break;
        }

        size_consumed_including_min_constraint +=
            flex_basis_with_min_max + child_margin_main_axis + child_leading_gap_main_axis;
        size_consumed +=
            flex_basis_with_min_max + child_margin_main_axis + child_leading_gap_main_axis;

        if child.is_node_flexible() {
            total_flex_grow_factors += child.resolve_flex_grow();
            total_flex_shrink_scaled_factors +=
                -child.resolve_flex_shrink() * child.borrow().layout.computed_flex_basis.unwrap();
        }

        items_in_flow.push(child);
        iterator.index += 1;
    }

    if total_flex_grow_factors > 0.0 && total_flex_grow_factors < 1.0 {
        total_flex_grow_factors = 1.0;
    }
    if total_flex_shrink_scaled_factors > 0.0 && total_flex_shrink_scaled_factors < 1.0 {
        total_flex_shrink_scaled_factors = 1.0;
    }

    let layout = FlexLineRunningLayout {
        total_flex_grow_factors,
        total_flex_shrink_scaled_factors,
        ..FlexLineRunningLayout::default()
    };

    FlexLine {
        items_in_flow,
        size_consumed,
        number_of_auto_margins,
        layout,
    }
}

#[allow(dead_code)]
pub fn _unused(_: FlexDirection) {}
