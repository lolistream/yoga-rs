//! Ported from `tests/YGTreeMutationTest.cpp` (upstream).

#[macro_use]
mod common;

use yoga::NodeRef;

fn get_children(node: &NodeRef) -> Vec<NodeRef> {
    let count = node.child_count();
    (0..count).map(|i| node.get_child(i)).collect()
}

#[test]
fn set_children_adds_children_to_parent() {
    let root = NodeRef::new();
    let root_child0 = NodeRef::new();
    let root_child1 = NodeRef::new();

    let children = vec![root_child0.clone(), root_child1.clone()];
    root.set_children(&children);

    let expected_children = vec![root_child0.clone(), root_child1.clone()];
    assert_eq!(get_children(&root), expected_children);

    let owners = vec![root_child0.owner(), root_child1.owner()];
    let expected_owners = vec![Some(root.clone()), Some(root.clone())];
    assert_eq!(owners, expected_owners);
}

#[test]
fn set_children_to_empty_removes_old_children() {
    let root = NodeRef::new();
    let root_child0 = NodeRef::new();
    let root_child1 = NodeRef::new();

    let children = vec![root_child0.clone(), root_child1.clone()];
    root.set_children(&children);
    root.set_children(&[]);

    let expected_children: Vec<NodeRef> = Vec::new();
    assert_eq!(get_children(&root), expected_children);

    let owners = vec![root_child0.owner(), root_child1.owner()];
    let expected_owners: Vec<Option<NodeRef>> = vec![None, None];
    assert_eq!(owners, expected_owners);
}

#[test]
fn set_children_replaces_non_common_children() {
    let root = NodeRef::new();
    let root_child0 = NodeRef::new();
    let root_child1 = NodeRef::new();

    let children1 = vec![root_child0.clone(), root_child1.clone()];
    root.set_children(&children1);

    let root_child2 = NodeRef::new();
    let root_child3 = NodeRef::new();

    let children2 = vec![root_child2.clone(), root_child3.clone()];
    root.set_children(&children2);

    let expected_children = vec![root_child2.clone(), root_child3.clone()];
    assert_eq!(get_children(&root), expected_children);

    let owners = vec![root_child0.owner(), root_child1.owner()];
    let expected_owners: Vec<Option<NodeRef>> = vec![None, None];
    assert_eq!(owners, expected_owners);
}

#[test]
fn set_children_keeps_and_reorders_common_children() {
    let root = NodeRef::new();
    let root_child0 = NodeRef::new();
    let root_child1 = NodeRef::new();
    let root_child2 = NodeRef::new();

    let children1 = vec![root_child0.clone(), root_child1.clone(), root_child2.clone()];
    root.set_children(&children1);

    let root_child3 = NodeRef::new();

    let children2 = vec![root_child2.clone(), root_child1.clone(), root_child3.clone()];
    root.set_children(&children2);

    let expected_children = vec![root_child2.clone(), root_child1.clone(), root_child3.clone()];
    assert_eq!(get_children(&root), expected_children);

    let owners = vec![
        root_child0.owner(),
        root_child1.owner(),
        root_child2.owner(),
        root_child3.owner(),
    ];
    let expected_owners: Vec<Option<NodeRef>> = vec![
        None,
        Some(root.clone()),
        Some(root.clone()),
        Some(root.clone()),
    ];
    assert_eq!(owners, expected_owners);
}
