//! Ported from `tests/YGDirtiedTest.cpp`.

use std::cell::Cell;
use std::rc::Rc;
use yoga::{Align, Direction, NodeRef, YG_UNDEFINED};

fn install_counter(node: &NodeRef) -> Rc<Cell<i32>> {
    let counter = Rc::new(Cell::new(0));
    let counter_clone = counter.clone();
    node.set_dirtied_fn(move |_n: &NodeRef| {
        counter_clone.set(counter_clone.get() + 1);
    });
    counter
}

#[test]
fn dirtied() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let counter = install_counter(&root);
    assert_eq!(0, counter.get());

    // First explicit dirty call invokes the callback.
    root.set_dirty(true);
    assert_eq!(1, counter.get());

    // Second consecutive dirty is a no-op.
    root.set_dirty(true);
    assert_eq!(1, counter.get());
}

#[test]
fn dirtied_propagation() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(20.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::new();
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(20.0);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let counter = install_counter(&root);
    assert_eq!(0, counter.get());

    // First propagation invokes the callback.
    root_child0.mark_dirty_and_propagate();
    assert_eq!(1, counter.get());

    // Subsequent calls don't re-dirty (already dirty).
    root_child0.mark_dirty_and_propagate();
    assert_eq!(1, counter.get());
}

#[test]
fn dirtied_hierarchy() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(20.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::new();
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(20.0);
    root.insert_child(&root_child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let counter = install_counter(&root_child0);
    assert_eq!(0, counter.get());

    // Marking the root dirty must NOT fire the child callback.
    root.mark_dirty_and_propagate();
    assert_eq!(0, counter.get());

    // Marking a sibling dirty must NOT fire the child callback.
    root_child1.mark_dirty_and_propagate();
    assert_eq!(0, counter.get());

    // Explicit dirty on the watched child fires its callback.
    root_child0.mark_dirty_and_propagate();
    assert_eq!(1, counter.get());
}
