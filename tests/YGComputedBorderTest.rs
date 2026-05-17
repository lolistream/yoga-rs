//! Ported from `yoga-ts/tests/YGComputedBorderTest.test.ts` (JS-only suite).

#[macro_use]
mod common;

use yoga::{Direction, Edge, NodeRef};

#[test]
fn border_start() {
    let root = NodeRef::new();
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    root.set_style_border(Edge::Start, 10.0);

    root.calculate_layout(100.0, 100.0, Direction::LTR);
    assert_float_eq!(10.0, root.layout_border(Edge::Left));
    assert_float_eq!(0.0, root.layout_border(Edge::Right));

    root.calculate_layout(100.0, 100.0, Direction::RTL);
    assert_float_eq!(0.0, root.layout_border(Edge::Left));
    assert_float_eq!(10.0, root.layout_border(Edge::Right));
}
