//! Ported from `yoga-ts/tests/YGHasNewLayout.test.ts` (JS-only suite).
//!
//! `markLayoutSeen()` is the JS API for clearing the `has_new_layout` flag —
//! the equivalent of upstream `YGNodeMarkLayoutSeen` and our existing
//! `set_has_new_layout(false)`.

#[macro_use]
mod common;

use yoga::{Align, Direction, NodeRef, YG_UNDEFINED};

fn mark_layout_seen(node: &NodeRef) {
    node.set_has_new_layout(false);
}

#[test]
fn new_layout_can_be_marked_seen() {
    let root = NodeRef::new();
    mark_layout_seen(&root);
    assert!(!root.has_new_layout());
}

#[test]
fn new_layout_calculating_layout_marks_layout_as_unseen() {
    let root = NodeRef::new();
    mark_layout_seen(&root);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert!(root.has_new_layout());
}

#[test]
fn new_layout_calculated_layout_can_be_marked_seen() {
    let root = NodeRef::new();
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    mark_layout_seen(&root);
    assert!(!root.has_new_layout());
}

#[test]
fn new_layout_recalculating_layout_does_mark_as_unseen() {
    let root = NodeRef::new();
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    mark_layout_seen(&root);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert!(root.has_new_layout());
}

#[test]
fn new_layout_reset_also_resets_layout_seen() {
    let root = NodeRef::new();
    mark_layout_seen(&root);
    root.reset();
    assert!(root.has_new_layout());
}

#[test]
fn new_layout_children_sets_new_layout() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_align_items(Align::FlexStart);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(20.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::new();
    root_child1.set_style_align_items(Align::FlexStart);
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(20.0);
    root.insert_child(&root_child1, 0);

    assert!(root.has_new_layout());
    assert!(root_child0.has_new_layout());
    assert!(root_child1.has_new_layout());

    mark_layout_seen(&root);
    mark_layout_seen(&root_child0);
    mark_layout_seen(&root_child1);

    assert!(!root.has_new_layout());
    assert!(!root_child0.has_new_layout());
    assert!(!root_child1.has_new_layout());

    root_child1.set_style_height(30.0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert!(root.has_new_layout());
    assert!(root_child0.has_new_layout());
    assert!(root_child1.has_new_layout());
}
