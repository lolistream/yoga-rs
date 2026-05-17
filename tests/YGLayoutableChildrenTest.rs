//! Ported from `tests/YGLayoutableChildrenTest.cpp`.

mod common;

use yoga::{Display, NodeRef};

#[test]
fn layoutable_children_single_contents_node() {
    let root = NodeRef::new();
    let root_child0 = NodeRef::new();
    let root_child1 = NodeRef::new();
    let root_child2 = NodeRef::new();
    let root_grandchild0 = NodeRef::new();
    let root_grandchild1 = NodeRef::new();

    root.insert_child(&root_child0, 0);
    root.insert_child(&root_child1, 1);
    root.insert_child(&root_child2, 2);

    root_child1.insert_child(&root_grandchild0, 0);
    root_child1.insert_child(&root_grandchild1, 1);

    root_child1.set_style_display(Display::Contents);

    let order = [
        root_child0.clone(),
        root_grandchild0.clone(),
        root_grandchild1.clone(),
        root_child2.clone(),
    ];
    let got = root.get_layout_children();
    assert_eq!(order.len(), got.len());
    for (a, b) in order.iter().zip(got.iter()) {
        assert_eq!(a, b);
    }
}

#[test]
fn layoutable_children_multiple_contents_nodes() {
    let root = NodeRef::new();
    let c0 = NodeRef::new();
    let c1 = NodeRef::new();
    let c2 = NodeRef::new();
    let g0 = NodeRef::new();
    let g1 = NodeRef::new();
    let g2 = NodeRef::new();
    let g3 = NodeRef::new();
    let g4 = NodeRef::new();
    let g5 = NodeRef::new();

    root.insert_child(&c0, 0);
    root.insert_child(&c1, 1);
    root.insert_child(&c2, 2);

    c0.insert_child(&g0, 0);
    c0.insert_child(&g1, 1);
    c1.insert_child(&g2, 0);
    c1.insert_child(&g3, 1);
    c2.insert_child(&g4, 0);
    c2.insert_child(&g5, 1);

    c0.set_style_display(Display::Contents);
    c1.set_style_display(Display::Contents);
    c2.set_style_display(Display::Contents);

    let order = [g0, g1, g2, g3, g4, g5];
    let got = root.get_layout_children();
    assert_eq!(order.len(), got.len());
    for (a, b) in order.iter().zip(got.iter()) {
        assert_eq!(a, b);
    }
}

#[test]
fn layoutable_children_nested_contents_nodes() {
    let root = NodeRef::new();
    let c0 = NodeRef::new();
    let c1 = NodeRef::new();
    let c2 = NodeRef::new();
    let g0 = NodeRef::new();
    let g1 = NodeRef::new();
    let gg0 = NodeRef::new();
    let gg1 = NodeRef::new();

    root.insert_child(&c0, 0);
    root.insert_child(&c1, 1);
    root.insert_child(&c2, 2);

    c1.insert_child(&g0, 0);
    c1.insert_child(&g1, 1);

    g1.insert_child(&gg0, 0);
    g1.insert_child(&gg1, 1);

    c1.set_style_display(Display::Contents);
    g1.set_style_display(Display::Contents);

    let order = [c0, g0, gg0, gg1, c2];
    let got = root.get_layout_children();
    assert_eq!(order.len(), got.len());
    for (a, b) in order.iter().zip(got.iter()) {
        assert_eq!(a, b);
    }
}

#[test]
fn layoutable_children_contents_leaf_node() {
    let root = NodeRef::new();
    let c0 = NodeRef::new();
    let c1 = NodeRef::new();
    let c2 = NodeRef::new();

    root.insert_child(&c0, 0);
    root.insert_child(&c1, 1);
    root.insert_child(&c2, 2);

    c1.set_style_display(Display::Contents);

    let order = [c0, c2];
    let got = root.get_layout_children();
    assert_eq!(order.len(), got.len());
    for (a, b) in order.iter().zip(got.iter()) {
        assert_eq!(a, b);
    }
}

#[test]
fn layoutable_children_contents_root_node() {
    let root = NodeRef::new();
    let c0 = NodeRef::new();
    let c1 = NodeRef::new();
    let c2 = NodeRef::new();

    root.insert_child(&c0, 0);
    root.insert_child(&c1, 1);
    root.insert_child(&c2, 2);

    root.set_style_display(Display::Contents);

    let order = [c0, c1, c2];
    let got = root.get_layout_children();
    assert_eq!(order.len(), got.len());
    for (a, b) in order.iter().zip(got.iter()) {
        assert_eq!(a, b);
    }
}
