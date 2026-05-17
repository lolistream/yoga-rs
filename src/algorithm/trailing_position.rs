//! Mirrors `yoga/algorithm/TrailingPosition.{h,cpp}`.

use crate::enums::FlexDirection;
use crate::node::NodeRef;

pub fn get_position_of_opposite_edge(
    position: f32,
    axis: FlexDirection,
    containing_node: &NodeRef,
    node: &NodeRef,
) -> f32 {
    containing_node.borrow().layout.measured_dimension(axis.dimension())
        - node.borrow().layout.measured_dimension(axis.dimension())
        - position
}

pub fn set_child_trailing_position(node: &NodeRef, child: &NodeRef, axis: FlexDirection) {
    let pos_start = child.borrow().layout.position(axis.flex_start_edge());
    let opposite = get_position_of_opposite_edge(pos_start, axis, node, child);
    child.borrow_mut().layout.set_position(axis.flex_end_edge(), opposite);
}

pub fn needs_trailing_position(axis: FlexDirection) -> bool {
    matches!(axis, FlexDirection::RowReverse | FlexDirection::ColumnReverse)
}
