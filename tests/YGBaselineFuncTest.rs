//! Ported from `tests/YGBaselineFuncTest.cpp` (upstream).

#[macro_use]
mod common;

use yoga::{Align, Direction, FlexDirection, NodeRef, YG_UNDEFINED};

#[test]
fn align_baseline_customer_func() {
    let root = NodeRef::new();
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);
    root.set_style_width(100.0);
    root.set_style_height(100.0);

    let root_child0 = NodeRef::new();
    root_child0.set_style_width(50.0);
    root_child0.set_style_height(50.0);
    root.insert_child(&root_child0, 0);

    let root_child1 = NodeRef::new();
    root_child1.set_style_width(50.0);
    root_child1.set_style_height(20.0);
    root.insert_child(&root_child1, 1);

    let baseline_value: f32 = 10.0;
    let root_child1_child0 = NodeRef::new();
    root_child1_child0.set_style_width(50.0);
    root_child1_child0.set_baseline_fn(move |_n: &NodeRef, _w: f32, _h: f32| baseline_value);
    root_child1_child0.set_style_height(20.0);
    root_child1.insert_child(&root_child1_child0, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    assert_float_eq!(0.0, root.layout_left());
    assert_float_eq!(0.0, root.layout_top());
    assert_float_eq!(100.0, root.layout_width());
    assert_float_eq!(100.0, root.layout_height());

    assert_float_eq!(0.0, root_child0.layout_left());
    assert_float_eq!(0.0, root_child0.layout_top());
    assert_float_eq!(50.0, root_child0.layout_width());
    assert_float_eq!(50.0, root_child0.layout_height());

    assert_float_eq!(50.0, root_child1.layout_left());
    assert_float_eq!(40.0, root_child1.layout_top());
    assert_float_eq!(50.0, root_child1.layout_width());
    assert_float_eq!(20.0, root_child1.layout_height());

    assert_float_eq!(0.0, root_child1_child0.layout_left());
    assert_float_eq!(0.0, root_child1_child0.layout_top());
    assert_float_eq!(50.0, root_child1_child0.layout_width());
    assert_float_eq!(20.0, root_child1_child0.layout_height());
}
