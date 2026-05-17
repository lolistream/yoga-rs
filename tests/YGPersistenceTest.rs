//! Ported from `tests/YGPersistenceTest.cpp` (upstream).

#[macro_use]
mod common;

use yoga::{Direction, NodeRef, YG_UNDEFINED};

fn config_new() -> yoga::ConfigRef {
    yoga::config::new_config()
}

fn node_new(cfg: &yoga::ConfigRef) -> NodeRef {
    NodeRef::with_config(cfg.clone())
}

#[test]
fn cloning_shared_root() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_basis(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(1.0);
    root.insert_child(&root_child1, 1);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(75.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child1.layout_left());
    assert_float_eq!(75.0, root_child1.layout_top());
    assert_float_eq!(100.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());

    let root2 = root.clone_node();
    root2.set_style_width(100.0);

    assert_eq!(2, root2.child_count());
    // The children should have referential equality at this point.
    assert_eq!(root_child0, root2.get_child(0));
    assert_eq!(root_child1, root2.get_child(1));

    root2.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(2, root2.child_count());
    // Relayout with no changed input should result in referential equality.
    assert_eq!(root_child0, root2.get_child(0));
    assert_eq!(root_child1, root2.get_child(1));

    root2.set_style_width(150.0);
    root2.set_style_height(200.0);
    root2.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(2, root2.child_count());
    // Relayout with changed input should result in cloned children.
    let root2_child0 = root2.get_child(0);
    let root2_child1 = root2.get_child(1);
    assert_ne!(root_child0, root2_child0);
    assert_ne!(root_child1, root2_child1);

    // Everything in the root should remain unchanged.
    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(100.0, root_child0.layout_width());
    assert_float_eq!(75.0, root_child0.layout_height());

    assert_float_eq!(0.0, root_child1.layout_left());
    assert_float_eq!(75.0, root_child1.layout_top());
    assert_float_eq!(100.0, root_child1.layout_width());
    assert_float_eq!(25.0, root_child1.layout_height());

    // The new root now has new layout.
    assert_float_eq!(0.0, root2.layout_left());
    assert_float_eq!(0.0, root2.layout_top());
    assert_float_eq!(150.0, root2.layout_width());
    assert_float_eq!(200.0, root2.layout_height());

    assert_float_eq!(0.0, root2_child0.layout_left());
    assert_float_eq!(0.0, root2_child0.layout_top());
    assert_float_eq!(150.0, root2_child0.layout_width());
    assert_float_eq!(125.0, root2_child0.layout_height());

    assert_float_eq!(0.0, root2_child1.layout_left());
    assert_float_eq!(125.0, root2_child1.layout_top());
    assert_float_eq!(150.0, root2_child1.layout_width());
    assert_float_eq!(75.0, root2_child1.layout_height());
}

#[test]
fn mutating_children_of_a_clone_clones_only_after_layout() {
    let config = config_new();

    let root = node_new(&config);
    assert_eq!(0, root.child_count());

    let root2 = root.clone_node();
    assert_eq!(0, root2.child_count());

    let root2_child0 = node_new(&config);
    root2.insert_child(&root2_child0, 0);

    assert_eq!(0, root.child_count());
    assert_eq!(1, root2.child_count());

    let root3 = root2.clone_node();
    assert_eq!(1, root2.child_count());
    assert_eq!(1, root3.child_count());
    assert_eq!(root2.get_child(0), root3.get_child(0));

    let root3_child1 = node_new(&config);
    root3.insert_child(&root3_child1, 1);
    assert_eq!(1, root2.child_count());
    assert_eq!(2, root3.child_count());
    assert_eq!(root3_child1, root3.get_child(1));
    assert_eq!(root2.get_child(0), root3.get_child(0));

    let root4 = root3.clone_node();
    assert_eq!(root3_child1, root4.get_child(1));

    root4.remove_child(&root3_child1);
    assert_eq!(2, root3.child_count());
    assert_eq!(1, root4.child_count());
    assert_eq!(root3.get_child(0), root4.get_child(0));

    root4.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert_ne!(root3.get_child(0), root4.get_child(0));
    root3.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    assert_ne!(root2.get_child(0), root3.get_child(0));
}

#[test]
fn cloning_two_levels() {
    let config = config_new();

    let root = node_new(&config);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = node_new(&config);
    root_child0.set_style_flex_grow(1.0);
    root_child0.set_style_flex_basis(15.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = node_new(&config);
    root_child1.set_style_flex_grow(1.0);
    root.insert_child(&root_child1, 1);

    let root_child1_0 = node_new(&config);
    root_child1_0.set_style_flex_basis(10.0);
    root_child1_0.set_style_flex_grow(1.0);
    root_child1.insert_child(&root_child1_0, 0);

    let root_child1_1 = node_new(&config);
    root_child1_1.set_style_flex_basis(25.0);
    root_child1.insert_child(&root_child1_1, 1);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(40.0, root_child0.layout_height());
    assert_float_eq!(60.0, root_child1.layout_height());
    assert_float_eq!(35.0, root_child1_0.layout_height());
    assert_float_eq!(25.0, root_child1_1.layout_height());

    let root2_child0 = root_child0.clone_node();
    let root2_child1 = root_child1.clone_node();
    let root2 = root.clone_node();

    root2_child0.set_style_flex_grow(0.0);
    root2_child0.set_style_flex_basis(40.0);

    root2.remove_all_children();
    root2.insert_child(&root2_child0, 0);
    root2.insert_child(&root2_child1, 1);
    assert_eq!(2, root2.child_count());

    root2.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    // Original root is unchanged.
    assert_float_eq!(40.0, root_child0.layout_height());
    assert_float_eq!(60.0, root_child1.layout_height());
    assert_float_eq!(35.0, root_child1_0.layout_height());
    assert_float_eq!(25.0, root_child1_1.layout_height());

    // New root has new layout at the top.
    assert_float_eq!(40.0, root2_child0.layout_height());
    assert_float_eq!(60.0, root2_child1.layout_height());

    // The deeper children are untouched.
    assert_eq!(root2_child1.get_child(0), root_child1_0);
    assert_eq!(root2_child1.get_child(1), root_child1_1);
}

#[test]
fn cloning_and_freeing() {
    // Mirrors `tests/YGPersistenceTest.cpp::cloning_and_freeing`. Equivalent
    // to upstream's `TestUtil::startCountingNodes`/`stopCountingNodes` —
    // verifies that every allocated node is freed.
    let baseline = yoga::node::node_instance_count();

    let config = config_new();

    let root = node_new(&config);
    let root_child0 = node_new(&config);
    let root_child1 = node_new(&config);
    root.insert_child(&root_child0, 0);
    root.insert_child(&root_child1, 1);

    let root2 = root.clone_node();

    drop(root);
    drop(root2);
    drop(root_child0);
    drop(root_child1);

    assert_eq!(baseline, yoga::node::node_instance_count(),
        "all allocated nodes should be freed");
}

#[test]
fn mixed_shared_and_owned_children() {
    // Don't try this at home!

    let root0 = NodeRef::new();
    let root1 = NodeRef::new();

    let root0_child0 = NodeRef::new();
    let root0_child0_0 = NodeRef::new();
    root0.insert_child(&root0_child0, 0);
    root0_child0.insert_child(&root0_child0_0, 0);

    let root1_child0 = NodeRef::new();
    let root1_child2 = NodeRef::new();
    root1.insert_child(&root1_child0, 0);
    root1.insert_child(&root1_child2, 1);

    // Insert root0_child0 as a shared child of root1 at index 1 without
    // taking ownership.
    let mut children = root1.children();
    children.insert(1, root0_child0.clone());
    root1.set_children(&children);

    let second_child = root1.get_child(1);
    assert_eq!(second_child, root0.get_child(0));
    assert_eq!(second_child.get_child(0), root0_child0.get_child(0));

    root1.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    let second_child = root1.get_child(1);
    assert_ne!(second_child, root0.get_child(0));
    assert_eq!(second_child.owner(), Some(root1.clone()));
    assert_ne!(second_child.get_child(0), root0_child0.get_child(0));
    assert_eq!(
        second_child.get_child(0).owner(),
        Some(second_child.clone())
    );
}
