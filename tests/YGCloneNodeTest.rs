//! Ported from `tests/YGCloneNodeTest.cpp` (upstream).

#[macro_use]
mod common;

use yoga::{Direction, Display, NodeRef, PositionType, YG_UNDEFINED};

fn recursively_assert_proper_node_ownership(node: &NodeRef) {
    for i in 0..node.child_count() {
        let child = node.get_child(i);
        let owner = child.owner();
        assert!(owner.is_some(), "child has no owner");
        assert_eq!(owner.as_ref().unwrap(), node);
        recursively_assert_proper_node_ownership(&child);
    }
}

#[test]
fn absolute_node_cloned_with_static_parent() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_position_type(PositionType::Static);
    root_child0.set_style_width(10.0);
    root_child0.set_style_height(10.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = NodeRef::new();
    root_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0.set_style_width_percent(1.0);
    root_child0_child0.set_style_height(1.0);
    root_child0.insert_child(&root_child0_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let cloned_root = root.clone_node();
    cloned_root.set_style_width(110.0);
    cloned_root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    recursively_assert_proper_node_ownership(&cloned_root);
}

#[test]
fn absolute_node_cloned_through_nested_display_contents() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let wrapper = NodeRef::new();
    wrapper.set_style_position_type(PositionType::Static);
    wrapper.set_style_width(50.0);
    wrapper.set_style_height(50.0);
    root.insert_child(&wrapper, 0);

    let static1 = NodeRef::new();
    static1.set_style_position_type(PositionType::Static);
    static1.set_style_flex_grow(1.0);
    wrapper.insert_child(&static1, 0);

    let contents1 = NodeRef::new();
    contents1.set_style_display(Display::Contents);
    static1.insert_child(&contents1, 0);

    let contents2 = NodeRef::new();
    contents2.set_style_display(Display::Contents);
    contents1.insert_child(&contents2, 0);

    let absolute = NodeRef::new();
    absolute.set_style_position_type(PositionType::Absolute);
    absolute.set_style_width_percent(50.0);
    absolute.set_style_height(1.0);
    contents2.insert_child(&absolute, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let cloned_root = root.clone_node();
    cloned_root.set_style_width(200.0);
    cloned_root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    recursively_assert_proper_node_ownership(&cloned_root);
}

#[test]
fn absolute_node_cloned_with_static_ancestors() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_position_type(PositionType::Static);
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child0_child0 = NodeRef::new();
    root_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0.set_style_width(40.0);
    root_child0_child0.set_style_height(40.0);
    root_child0.insert_child(&root_child0_child0, 0);

    let root_child0_child0_child0 = NodeRef::new();
    root_child0_child0_child0.set_style_position_type(PositionType::Static);
    root_child0_child0_child0.set_style_width(30.0);
    root_child0_child0_child0.set_style_height(30.0);
    root_child0_child0.insert_child(&root_child0_child0_child0, 0);

    let root_child0_child0_child0_child0 = NodeRef::new();
    root_child0_child0_child0_child0.set_style_position_type(PositionType::Absolute);
    root_child0_child0_child0_child0.set_style_width_percent(1.0);
    root_child0_child0_child0_child0.set_style_height(1.0);
    root_child0_child0_child0.insert_child(&root_child0_child0_child0_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let cloned_root = root.clone_node();
    cloned_root.set_style_width(110.0);
    cloned_root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    recursively_assert_proper_node_ownership(&cloned_root);
}
