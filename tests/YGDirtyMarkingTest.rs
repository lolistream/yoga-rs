//! Ported from `tests/YGDirtyMarkingTest.cpp` (upstream).

#[macro_use]
mod common;

use yoga::{Align, Direction, Display, Errata, FlexDirection, NodeRef, YG_UNDEFINED};

#[test]
fn dirty_propagation() {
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

    root_child0.set_style_width(20.0);

    assert!(root_child0.is_dirty());
    assert!(!root_child1.is_dirty());
    assert!(root.is_dirty());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert!(!root_child0.is_dirty());
    assert!(!root_child1.is_dirty());
    assert!(!root.is_dirty());
}

#[test]
fn dirty_propagation_only_if_prop_changed() {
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

    root_child0.set_style_width(50.0);

    assert!(!root_child0.is_dirty());
    assert!(!root_child1.is_dirty());
    assert!(!root.is_dirty());
}

#[test]
fn dirty_propagation_changing_layout_config() {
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

    let root_child0_child0 = NodeRef::new();
    root_child0_child0.set_style_width(25.0);
    root_child0_child0.set_style_height(20.0);
    root.insert_child(&root_child0_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert!(!root.is_dirty());
    assert!(!root_child0.is_dirty());
    assert!(!root_child1.is_dirty());
    assert!(!root_child0_child0.is_dirty());

    let new_config = yoga::config::new_config();
    new_config.borrow_mut().set_errata(Errata::STRETCH_FLEX_BASIS);
    root_child0.set_config(new_config);

    assert!(root.is_dirty());
    assert!(root_child0.is_dirty());
    assert!(!root_child1.is_dirty());
    assert!(!root_child0_child0.is_dirty());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert!(!root.is_dirty());
    assert!(!root_child0.is_dirty());
    assert!(!root_child1.is_dirty());
    assert!(!root_child0_child0.is_dirty());
}

#[test]
fn dirty_propagation_changing_benign_config() {
    // Mirrors `tests/YGDirtyMarkingTest.cpp::dirty_propagation_changing_benign_config`.
    // Switching to a different config that differs only in the logger
    // callback (a benign change) should NOT invalidate the layout.
    let config1 = yoga::config::new_config();
    let config2 = yoga::config::new_config();
    config2.borrow_mut().set_logger(|_, _, _| {});

    let root = NodeRef::with_config(config1.clone());
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let child = NodeRef::with_config(config1.clone());
    root.insert_child(&child, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert!(!root.is_dirty());
    assert!(!child.is_dirty());

    // Switch to config2 — only logger differs, which is benign.
    root.set_config(config2.clone());
    child.set_config(config2);
    assert!(!root.is_dirty());
    assert!(!child.is_dirty());
}

#[test]
fn dirty_mark_all_children_as_dirty_when_display_changes() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_height(100.0);

    let child0 = NodeRef::new();
    child0.set_style_flex_grow(1.0);
    let child1 = NodeRef::new();
    child1.set_style_flex_grow(1.0);

    let child1_child0 = NodeRef::new();
    let child1_child0_child0 = NodeRef::new();
    child1_child0_child0.set_style_width(8.0);
    child1_child0_child0.set_style_height(16.0);

    child1_child0.insert_child(&child1_child0_child0, 0);

    child1.insert_child(&child1_child0, 0);
    root.insert_child(&child0, 0);
    root.insert_child(&child1, 0);

    child0.set_style_display(Display::Flex);
    child1.set_style_display(Display::None);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert_float_eq!(0.0, child1_child0_child0.layout_width());
    assert_float_eq!(0.0, child1_child0_child0.layout_height());

    child0.set_style_display(Display::None);
    child1.set_style_display(Display::Flex);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert_float_eq!(8.0, child1_child0_child0.layout_width());
    assert_float_eq!(16.0, child1_child0_child0.layout_height());

    child0.set_style_display(Display::Flex);
    child1.set_style_display(Display::None);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert_float_eq!(0.0, child1_child0_child0.layout_width());
    assert_float_eq!(0.0, child1_child0_child0.layout_height());

    child0.set_style_display(Display::None);
    child1.set_style_display(Display::Flex);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert_float_eq!(8.0, child1_child0_child0.layout_width());
    assert_float_eq!(16.0, child1_child0_child0.layout_height());
}

#[test]
fn dirty_node_only_if_children_are_actually_removed() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(50.0);
    root.set_style_height(50.0);

    let child0 = NodeRef::new();
    child0.set_style_width(50.0);
    child0.set_style_height(25.0);
    root.insert_child(&child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let child1 = NodeRef::new();
    root.remove_child(&child1);
    assert!(!root.is_dirty());

    root.remove_child(&child0);
    assert!(root.is_dirty());
}

#[test]
fn dirty_node_only_if_undefined_values_gets_set_to_undefined() {
    let root = NodeRef::new();
    root.set_style_width(50.0);
    root.set_style_height(50.0);
    root.set_style_min_width(YG_UNDEFINED);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert!(!root.is_dirty());

    root.set_style_min_width(YG_UNDEFINED);

    assert!(!root.is_dirty());
}

#[test]
fn dirty_removed_child_node() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let child = NodeRef::new();
    child.set_style_width(50.0);
    child.set_style_height(50.0);
    root.insert_child(&child, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert!(!child.is_dirty());

    root.remove_child(&child);

    // Child should be marked dirty after removal so layout is recalculated
    // when the child is reused (e.g., in a recycling view system).
    assert!(child.is_dirty());
}

#[test]
fn dirty_removed_child_nodes_when_removing_all() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let child0 = NodeRef::new();
    child0.set_style_width(50.0);
    child0.set_style_height(25.0);
    root.insert_child(&child0, 0);

    let child1 = NodeRef::new();
    child1.set_style_width(50.0);
    child1.set_style_height(25.0);
    root.insert_child(&child1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert!(!child0.is_dirty());
    assert!(!child1.is_dirty());

    root.remove_all_children();

    // All children should be marked dirty after removal.
    assert!(child0.is_dirty());
    assert!(child1.is_dirty());
}
