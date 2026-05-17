//! Mirrors `yoga/algorithm/Align.{h,cpp}`.

use crate::enums::{Align, Display, Justify};
use crate::node::NodeRef;

pub fn resolve_child_alignment(node: &NodeRef, child: &NodeRef) -> Align {
    let child_align_self = child.borrow().style.align_self();
    let align = if child_align_self == Align::Auto {
        node.borrow().style.align_items()
    } else {
        child_align_self
    };

    if node.borrow().style.display() == Display::Flex
        && align == Align::Baseline
        && node.borrow().style.flex_direction().is_column()
    {
        return Align::FlexStart;
    }
    align
}

pub fn resolve_child_justification(node: &NodeRef, child: &NodeRef) -> Justify {
    let js = child.borrow().style.justify_self();
    if js == Justify::Auto {
        node.borrow().style.justify_items()
    } else {
        js
    }
}

/// Fallback alignment used when content overflows. See
/// https://www.w3.org/TR/css-align-3/#distribution-values
pub fn fallback_alignment(align: Align) -> Align {
    match align {
        Align::SpaceBetween | Align::Stretch => Align::FlexStart,
        Align::SpaceAround | Align::SpaceEvenly => Align::FlexStart,
        _ => align,
    }
}

pub fn fallback_justify(justify: Justify) -> Justify {
    match justify {
        Justify::SpaceBetween | Justify::SpaceAround | Justify::SpaceEvenly => Justify::FlexStart,
        _ => justify,
    }
}
