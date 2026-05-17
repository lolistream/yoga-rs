//! Mirrors `yoga/algorithm/AbsoluteLayout.{h,cpp}`.

use crate::algorithm::align::{resolve_child_alignment, resolve_child_justification};
use crate::algorithm::bound_axis::bound_axis;
use crate::algorithm::sizing_mode::SizingMode;
use crate::algorithm::trailing_position::{
    get_position_of_opposite_edge, needs_trailing_position, set_child_trailing_position,
};
use crate::enums::{
    Align, Dimension, Direction, Display, Errata, FlexDirection, Justify, PhysicalEdge,
    PositionType, Wrap,
};
use crate::node::NodeRef;
use crate::numeric::{is_defined, is_undefined};

fn set_flex_start_layout_position(
    parent: &NodeRef,
    child: &NodeRef,
    direction: Direction,
    axis: FlexDirection,
    containing_block_width: f32,
) {
    let mut position = child
        .borrow()
        .style
        .compute_flex_start_margin(axis, direction, containing_block_width)
        + parent.borrow().layout.border(axis.flex_start_edge());

    if !child.has_errata(Errata::ABSOLUTE_POSITION_WITHOUT_INSETS_EXCLUDES_PADDING)
        && parent.borrow().style.display() != Display::Grid
    {
        position += parent.borrow().layout.padding(axis.flex_start_edge());
    }
    child.set_layout_position(position, axis.flex_start_edge());
}

fn set_flex_end_layout_position(
    parent: &NodeRef,
    child: &NodeRef,
    direction: Direction,
    axis: FlexDirection,
    containing_block_width: f32,
) {
    let mut flex_end_position = parent.borrow().layout.border(axis.flex_end_edge())
        + child
            .borrow()
            .style
            .compute_flex_end_margin(axis, direction, containing_block_width);

    if !child.has_errata(Errata::ABSOLUTE_POSITION_WITHOUT_INSETS_EXCLUDES_PADDING)
        && parent.borrow().style.display() != Display::Grid
    {
        flex_end_position += parent.borrow().layout.padding(axis.flex_end_edge());
    }
    let pos = get_position_of_opposite_edge(flex_end_position, axis, parent, child);
    child.set_layout_position(pos, axis.flex_start_edge());
}

fn set_center_layout_position(
    parent: &NodeRef,
    child: &NodeRef,
    direction: Direction,
    axis: FlexDirection,
    containing_block_width: f32,
) {
    let mut parent_content_box_size = parent
        .borrow()
        .layout
        .measured_dimension(axis.dimension())
        - parent.borrow().layout.border(axis.flex_start_edge())
        - parent.borrow().layout.border(axis.flex_end_edge());

    if !child.has_errata(Errata::ABSOLUTE_POSITION_WITHOUT_INSETS_EXCLUDES_PADDING)
        && parent.borrow().style.display() != Display::Grid
    {
        parent_content_box_size -= parent.borrow().layout.padding(axis.flex_start_edge());
        parent_content_box_size -= parent.borrow().layout.padding(axis.flex_end_edge());
    }

    let child_outer_size = child.borrow().layout.measured_dimension(axis.dimension())
        + child
            .borrow()
            .style
            .compute_margin_for_axis(axis, containing_block_width);

    let mut position = (parent_content_box_size - child_outer_size) / 2.0
        + parent.borrow().layout.border(axis.flex_start_edge())
        + child
            .borrow()
            .style
            .compute_flex_start_margin(axis, direction, containing_block_width);

    if !child.has_errata(Errata::ABSOLUTE_POSITION_WITHOUT_INSETS_EXCLUDES_PADDING)
        && parent.borrow().style.display() != Display::Grid
    {
        position += parent.borrow().layout.padding(axis.flex_start_edge());
    }

    child.set_layout_position(position, axis.flex_start_edge());
}

pub fn justify_absolute_child(
    parent: &NodeRef,
    child: &NodeRef,
    direction: Direction,
    main_axis: FlexDirection,
    containing_block_width: f32,
) {
    let justify = if parent.borrow().style.display() == Display::Grid {
        resolve_child_justification(parent, child)
    } else {
        parent.borrow().style.justify_content()
    };
    match justify {
        Justify::Start
        | Justify::Auto
        | Justify::Stretch
        | Justify::FlexStart
        | Justify::SpaceBetween => {
            set_flex_start_layout_position(parent, child, direction, main_axis, containing_block_width)
        }
        Justify::End | Justify::FlexEnd => {
            set_flex_end_layout_position(parent, child, direction, main_axis, containing_block_width)
        }
        Justify::Center | Justify::SpaceAround | Justify::SpaceEvenly => {
            set_center_layout_position(parent, child, direction, main_axis, containing_block_width)
        }
    }
}

pub fn align_absolute_child(
    parent: &NodeRef,
    child: &NodeRef,
    direction: Direction,
    cross_axis: FlexDirection,
    containing_block_width: f32,
) {
    let mut item_align = resolve_child_alignment(parent, child);
    let parent_wrap = parent.borrow().style.flex_wrap();
    if parent_wrap == Wrap::WrapReverse {
        if item_align == Align::FlexEnd {
            item_align = Align::FlexStart;
        } else if item_align != Align::Center {
            item_align = Align::FlexEnd;
        }
    }
    match item_align {
        Align::Start
        | Align::Auto
        | Align::FlexStart
        | Align::Baseline
        | Align::SpaceAround
        | Align::SpaceBetween
        | Align::Stretch
        | Align::SpaceEvenly => set_flex_start_layout_position(
            parent,
            child,
            direction,
            cross_axis,
            containing_block_width,
        ),
        Align::End | Align::FlexEnd => set_flex_end_layout_position(
            parent,
            child,
            direction,
            cross_axis,
            containing_block_width,
        ),
        Align::Center => set_center_layout_position(
            parent,
            child,
            direction,
            cross_axis,
            containing_block_width,
        ),
    }
}

fn position_absolute_child(
    containing_node: &NodeRef,
    parent: &NodeRef,
    child: &NodeRef,
    direction: Direction,
    axis: FlexDirection,
    is_main_axis: bool,
    containing_block_width: f32,
    containing_block_height: f32,
) {
    let is_axis_row = axis.is_row();
    let containing_block_size = if is_axis_row {
        containing_block_width
    } else {
        containing_block_height
    };

    let s = child.borrow().style.clone();
    let inline_start_defined = s.is_inline_start_position_defined(axis, direction)
        && !s.is_inline_start_position_auto(axis, direction);
    let inline_end_defined = s.is_inline_end_position_defined(axis, direction)
        && !s.is_inline_end_position_auto(axis, direction);

    if inline_start_defined {
        let pos_rel_inline_start = s.compute_inline_start_position(axis, direction, containing_block_size)
            + containing_node
                .borrow()
                .style
                .compute_inline_start_border(axis, direction)
            + s.compute_inline_start_margin(axis, direction, containing_block_size);
        let pos = if axis.inline_start_edge(direction) != axis.flex_start_edge() {
            get_position_of_opposite_edge(pos_rel_inline_start, axis, containing_node, child)
        } else {
            pos_rel_inline_start
        };
        child.set_layout_position(pos, axis.flex_start_edge());
    } else if inline_end_defined {
        let pos_rel_inline_start = containing_node
            .borrow()
            .layout
            .measured_dimension(axis.dimension())
            - child.borrow().layout.measured_dimension(axis.dimension())
            - containing_node
                .borrow()
                .style
                .compute_inline_end_border(axis, direction)
            - s.compute_inline_end_margin(axis, direction, containing_block_size)
            - s.compute_inline_end_position(axis, direction, containing_block_size);
        let pos = if axis.inline_start_edge(direction) != axis.flex_start_edge() {
            get_position_of_opposite_edge(pos_rel_inline_start, axis, containing_node, child)
        } else {
            pos_rel_inline_start
        };
        child.set_layout_position(pos, axis.flex_start_edge());
    } else {
        if is_main_axis {
            justify_absolute_child(parent, child, direction, axis, containing_block_width);
        } else {
            align_absolute_child(parent, child, direction, axis, containing_block_width);
        }
    }
}

pub fn layout_absolute_child(
    containing_node: &NodeRef,
    node: &NodeRef,
    child: &NodeRef,
    containing_block_width: f32,
    containing_block_height: f32,
    width_mode: SizingMode,
    direction: Direction,
    generation_count: u32,
) {
    let main_axis = if node.borrow().style.display() == Display::Grid {
        FlexDirection::Row.resolve(direction)
    } else {
        node.borrow().style.flex_direction().resolve(direction)
    };
    let cross_axis = if node.borrow().style.display() == Display::Grid {
        FlexDirection::Column
    } else {
        main_axis.resolve_cross(direction)
    };
    let is_main_axis_row = main_axis.is_row();

    let mut child_width = f32::NAN;
    let mut child_height = f32::NAN;
    let mut child_width_sizing_mode = SizingMode::MaxContent;
    let child_height_sizing_mode;
    let _ = child_width_sizing_mode;

    let margin_row = child
        .borrow()
        .style
        .compute_margin_for_axis(FlexDirection::Row, containing_block_width);
    let margin_column = child
        .borrow()
        .style
        .compute_margin_for_axis(FlexDirection::Column, containing_block_width);

    if child.has_definite_length(Dimension::Width, containing_block_width) {
        child_width = child
            .resolved_dimension(
                direction,
                Dimension::Width,
                containing_block_width,
                containing_block_width,
            )
            .unwrap()
            + margin_row;
    } else {
        let cs = child.borrow().style.clone();
        if cs.is_flex_start_position_defined(FlexDirection::Row, direction)
            && cs.is_flex_end_position_defined(FlexDirection::Row, direction)
            && !cs.is_flex_start_position_auto(FlexDirection::Row, direction)
            && !cs.is_flex_end_position_auto(FlexDirection::Row, direction)
        {
            let cn = containing_node.borrow();
            let cs_p = containing_node.borrow().style.clone();
            child_width = cn.layout.measured_dimension(Dimension::Width)
                - (cs_p.compute_flex_start_border(FlexDirection::Row, direction)
                    + cs_p.compute_flex_end_border(FlexDirection::Row, direction))
                - (cs.compute_flex_start_position(
                    FlexDirection::Row,
                    direction,
                    containing_block_width,
                ) + cs.compute_flex_end_position(
                    FlexDirection::Row,
                    direction,
                    containing_block_width,
                ));
            drop(cn);
            child_width = bound_axis(
                child,
                FlexDirection::Row,
                direction,
                child_width,
                containing_block_width,
                containing_block_width,
            );
        }
    }

    if child.has_definite_length(Dimension::Height, containing_block_height) {
        child_height = child
            .resolved_dimension(
                direction,
                Dimension::Height,
                containing_block_height,
                containing_block_width,
            )
            .unwrap()
            + margin_column;
    } else {
        let cs = child.borrow().style.clone();
        if cs.is_flex_start_position_defined(FlexDirection::Column, direction)
            && cs.is_flex_end_position_defined(FlexDirection::Column, direction)
            && !cs.is_flex_start_position_auto(FlexDirection::Column, direction)
            && !cs.is_flex_end_position_auto(FlexDirection::Column, direction)
        {
            let cn = containing_node.borrow();
            let cs_p = containing_node.borrow().style.clone();
            child_height = cn.layout.measured_dimension(Dimension::Height)
                - (cs_p.compute_flex_start_border(FlexDirection::Column, direction)
                    + cs_p.compute_flex_end_border(FlexDirection::Column, direction))
                - (cs.compute_flex_start_position(
                    FlexDirection::Column,
                    direction,
                    containing_block_height,
                ) + cs.compute_flex_end_position(
                    FlexDirection::Column,
                    direction,
                    containing_block_height,
                ));
            drop(cn);
            child_height = bound_axis(
                child,
                FlexDirection::Column,
                direction,
                child_height,
                containing_block_height,
                containing_block_width,
            );
        }
    }

    let cs = child.borrow().style.clone();
    if is_undefined(child_width) != is_undefined(child_height)
        && cs.aspect_ratio().is_defined() {
            let ar = cs.aspect_ratio().unwrap();
            if is_undefined(child_width) {
                child_width = margin_row + (child_height - margin_column) * ar;
            } else if is_undefined(child_height) {
                child_height = margin_column + (child_width - margin_row) / ar;
            }
        }

    if is_undefined(child_width) || is_undefined(child_height) {
        child_width_sizing_mode = if is_undefined(child_width) {
            SizingMode::MaxContent
        } else {
            SizingMode::StretchFit
        };
        child_height_sizing_mode = if is_undefined(child_height) {
            SizingMode::MaxContent
        } else {
            SizingMode::StretchFit
        };

        if !is_main_axis_row
            && is_undefined(child_width)
            && width_mode != SizingMode::MaxContent
            && is_defined(containing_block_width)
            && containing_block_width > 0.0
        {
            child_width = containing_block_width;
            child_width_sizing_mode = SizingMode::FitContent;
        }

        crate::algorithm::calculate_layout::calculate_layout_internal(
            child,
            child_width,
            child_height,
            direction,
            child_width_sizing_mode,
            child_height_sizing_mode,
            containing_block_width,
            containing_block_height,
            false,
            generation_count,
        );

        child_width = child.borrow().layout.measured_dimension(Dimension::Width)
            + child
                .borrow()
                .style
                .compute_margin_for_axis(FlexDirection::Row, containing_block_width);
        child_height = child.borrow().layout.measured_dimension(Dimension::Height)
            + child
                .borrow()
                .style
                .compute_margin_for_axis(FlexDirection::Column, containing_block_width);
    }

    crate::algorithm::calculate_layout::calculate_layout_internal(
        child,
        child_width,
        child_height,
        direction,
        SizingMode::StretchFit,
        SizingMode::StretchFit,
        containing_block_width,
        containing_block_height,
        true,
        generation_count,
    );

    position_absolute_child(
        containing_node,
        node,
        child,
        direction,
        main_axis,
        true,
        containing_block_width,
        containing_block_height,
    );
    position_absolute_child(
        containing_node,
        node,
        child,
        direction,
        cross_axis,
        false,
        containing_block_width,
        containing_block_height,
    );
}

pub fn layout_absolute_descendants(
    containing_node: &NodeRef,
    current_node: &NodeRef,
    width_sizing_mode: SizingMode,
    current_node_direction: Direction,
    // `current_depth` was removed: upstream Yoga threads it through the
    // recursion but no decision in this function (or any of its callees)
    // reads it. The parameter only existed so the recursive call site
    // could compute `+1`; without a consumer it's dead state.
    generation_count: u32,
    current_node_left_offset_from_containing_block: f32,
    current_node_top_offset_from_containing_block: f32,
    containing_node_available_inner_width: f32,
    containing_node_available_inner_height: f32,
) -> bool {
    let mut has_new_layout = false;
    let children = current_node.get_layout_children();
    for child in children {
        let display = child.borrow().style.display();
        let pos_type = child.borrow().style.position_type();
        if display == Display::None {
            continue;
        }
        if pos_type == PositionType::Absolute {
            let absolute_errata =
                current_node.has_errata(Errata::ABSOLUTE_PERCENT_AGAINST_INNER_SIZE);
            let containing_block_width = if absolute_errata {
                containing_node_available_inner_width
            } else {
                containing_node.borrow().layout.measured_dimension(Dimension::Width)
                    - containing_node
                        .borrow()
                        .style
                        .compute_border_for_axis(FlexDirection::Row)
            };
            let containing_block_height = if absolute_errata {
                containing_node_available_inner_height
            } else {
                containing_node.borrow().layout.measured_dimension(Dimension::Height)
                    - containing_node
                        .borrow()
                        .style
                        .compute_border_for_axis(FlexDirection::Column)
            };

            layout_absolute_child(
                containing_node,
                current_node,
                &child,
                containing_block_width,
                containing_block_height,
                width_sizing_mode,
                current_node_direction,
                generation_count,
            );

            has_new_layout = has_new_layout || child.has_new_layout();

            let parent_main_axis = current_node
                .borrow()
                .style
                .flex_direction()
                .resolve(current_node_direction);
            let parent_cross_axis = parent_main_axis.resolve_cross(current_node_direction);

            if needs_trailing_position(parent_main_axis) {
                let main_insets_defined = if parent_main_axis.is_row() {
                    child.borrow().style.horizontal_insets_defined()
                } else {
                    child.borrow().style.vertical_insets_defined()
                };
                let ref_node = if main_insets_defined { containing_node } else { current_node };
                set_child_trailing_position(ref_node, &child, parent_main_axis);
            }
            if needs_trailing_position(parent_cross_axis) {
                let cross_insets_defined = if parent_cross_axis.is_row() {
                    child.borrow().style.horizontal_insets_defined()
                } else {
                    child.borrow().style.vertical_insets_defined()
                };
                let ref_node = if cross_insets_defined { containing_node } else { current_node };
                set_child_trailing_position(ref_node, &child, parent_cross_axis);
            }

            let child_left = child.borrow().layout.position(PhysicalEdge::Left);
            let child_top = child.borrow().layout.position(PhysicalEdge::Top);
            let child_left_offset_from_parent =
                if child.borrow().style.horizontal_insets_defined() {
                    child_left - current_node_left_offset_from_containing_block
                } else {
                    child_left
                };
            let child_top_offset_from_parent =
                if child.borrow().style.vertical_insets_defined() {
                    child_top - current_node_top_offset_from_containing_block
                } else {
                    child_top
                };
            child.set_layout_position(child_left_offset_from_parent, PhysicalEdge::Left);
            child.set_layout_position(child_top_offset_from_parent, PhysicalEdge::Top);
        } else if pos_type == PositionType::Static && !child.always_forms_containing_block() {
            child.clone_children_if_needed();
            crate::algorithm::calculate_layout::cleanup_contents_nodes_recursively(&child);
            let child_direction = child.resolve_direction(current_node_direction);
            let child_left_offset = current_node_left_offset_from_containing_block
                + child.borrow().layout.position(PhysicalEdge::Left);
            let child_top_offset = current_node_top_offset_from_containing_block
                + child.borrow().layout.position(PhysicalEdge::Top);

            let v = layout_absolute_descendants(
                containing_node,
                &child,
                width_sizing_mode,
                child_direction,
                generation_count,
                child_left_offset,
                child_top_offset,
                containing_node_available_inner_width,
                containing_node_available_inner_height,
            );
            has_new_layout = has_new_layout || v;
            if has_new_layout {
                child.set_has_new_layout(has_new_layout);
            }
        }
    }
    has_new_layout
}
