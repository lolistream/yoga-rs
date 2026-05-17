//! Mirrors `yoga/algorithm/Baseline.{h,cpp}`.

use crate::algorithm::align::resolve_child_alignment;
use crate::enums::{Align, Dimension, PhysicalEdge, PositionType};
use crate::node::NodeRef;

pub fn calculate_baseline(node: &NodeRef) -> f32 {
    if node.has_baseline_fn() {
        crate::event::publish(node, crate::event::EventData::NodeBaselineStart);
        let w = node.borrow().layout.measured_dimension(Dimension::Width);
        let h = node.borrow().layout.measured_dimension(Dimension::Height);
        let v = node.baseline(w, h);
        crate::event::publish(node, crate::event::EventData::NodeBaselineEnd);
        // Mirrors `calculateBaseline` which uses `assertFatalWithNode`; this
        // must abort in both debug and release builds.
        assert!(!v.is_nan(), "Expect custom baseline function to not return NaN");
        return v;
    }

    let mut baseline_child: Option<NodeRef> = None;
    for child in node.children() {
        if child.line_index() > 0 {
            break;
        }
        if child.borrow().style.position_type() == PositionType::Absolute {
            continue;
        }
        if resolve_child_alignment(node, &child) == Align::Baseline
            || child.is_reference_baseline()
        {
            baseline_child = Some(child);
            break;
        }
        if baseline_child.is_none() {
            baseline_child = Some(child);
        }
    }

    let Some(bc) = baseline_child else {
        return node.borrow().layout.measured_dimension(Dimension::Height);
    };
    let baseline = calculate_baseline(&bc);
    let top = bc.borrow().layout.position(PhysicalEdge::Top);
    baseline + top
}

pub fn is_baseline_layout(node: &NodeRef) -> bool {
    if node.borrow().style.flex_direction().is_column() {
        return false;
    }
    if node.borrow().style.align_items() == Align::Baseline {
        return true;
    }
    for child in node.children() {
        if child.borrow().style.position_type() != PositionType::Absolute
            && child.borrow().style.align_self() == Align::Baseline
        {
            return true;
        }
    }
    false
}
