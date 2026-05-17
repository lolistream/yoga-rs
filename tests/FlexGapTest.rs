//! Ported from `tests/FlexGapTest.cpp`.

#[macro_use]
mod common;

use yoga::{Direction, FlexDirection, Gutter, NodeRef, YG_UNDEFINED};

#[test]
fn gap_negative_value() {
    let config = yoga::config::new_config();

    let root = NodeRef::with_config(config.clone());
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_gap(Gutter::All, -20.0);
    root.set_style_height(200.0);

    let root_child0 = NodeRef::with_config(config.clone());
    root_child0.set_style_width(20.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::with_config(config.clone());
    root_child1.set_style_width(20.0);
    root.insert_child(&root_child1, 1);

    let root_child2 = NodeRef::with_config(config.clone());
    root_child2.set_style_width(20.0);
    root.insert_child(&root_child2, 2);

    let root_child3 = NodeRef::with_config(config.clone());
    root_child3.set_style_width(20.0);
    root.insert_child(&root_child3, 3);

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(80, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(0, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(20, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());

    assert_float_eq!(40, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(200, root_child2.layout_height());

    assert_float_eq!(60, root_child3.layout_left());
    assert_float_eq!(0, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(200, root_child3.layout_height());

    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::RTL);

    assert_float_eq!(0, root.layout_left());
    assert_float_eq!(0, root.layout_top());
    assert_float_eq!(80, root.layout_width());
    assert_float_eq!(200, root.layout_height());

    assert_float_eq!(60, root_child0.layout_left());
    assert_float_eq!(0, root_child0.layout_top());
    assert_float_eq!(20, root_child0.layout_width());
    assert_float_eq!(200, root_child0.layout_height());

    assert_float_eq!(40, root_child1.layout_left());
    assert_float_eq!(0, root_child1.layout_top());
    assert_float_eq!(20, root_child1.layout_width());
    assert_float_eq!(200, root_child1.layout_height());

    assert_float_eq!(20, root_child2.layout_left());
    assert_float_eq!(0, root_child2.layout_top());
    assert_float_eq!(20, root_child2.layout_width());
    assert_float_eq!(200, root_child2.layout_height());

    assert_float_eq!(0, root_child3.layout_left());
    assert_float_eq!(0, root_child3.layout_top());
    assert_float_eq!(20, root_child3.layout_width());
    assert_float_eq!(200, root_child3.layout_height());
}
