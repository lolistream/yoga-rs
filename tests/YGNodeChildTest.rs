//! Ported from `tests/YGNodeChildTest.cpp`.

use yoga::{float_is_undefined, Direction, NodeRef, YG_UNDEFINED};

#[test]
fn reset_layout_when_child_removed() {
    let root = NodeRef::new();

    let root_child0 = NodeRef::new();
    root_child0.set_style_width(100.0);
    root_child0.set_style_height(100.0);
    root.insert_child(&root_child0, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert_eq!(100.0, root_child0.layout_width());
    assert_eq!(100.0, root_child0.layout_height());

    root.remove_child(&root_child0);

    assert_eq!(0.0, root_child0.layout_left());
    assert_eq!(0.0, root_child0.layout_top());
    assert!(float_is_undefined(root_child0.layout_width()));
    assert!(float_is_undefined(root_child0.layout_height()));
}

#[test]
fn removed_child_can_be_reused_with_valid_layout() {
    let root = NodeRef::new();
    root.set_style_width(200.0);
    root.set_style_height(200.0);

    let child = NodeRef::new();
    child.set_style_width(100.0);
    child.set_style_height(100.0);
    root.insert_child(&child, 0);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(100.0, child.layout_width());
    assert_eq!(100.0, child.layout_height());

    root.remove_child(&child);

    assert!(float_is_undefined(child.layout_width()));
    assert!(float_is_undefined(child.layout_height()));
    assert!(child.is_dirty());

    root.insert_child(&child, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_eq!(100.0, child.layout_width());
    assert_eq!(100.0, child.layout_height());
    assert!(!child.is_dirty());
}
