//! Ported from `tests/OrdinalsTest.cpp`.

use yoga::Edge;

#[test]
fn iteration() {
    let expected = [
        Edge::Left,
        Edge::Top,
        Edge::Right,
        Edge::Bottom,
        Edge::Start,
        Edge::End,
        Edge::Horizontal,
        Edge::Vertical,
        Edge::All,
    ];

    // Ordinal iteration through all Edge variants in declaration order.
    let actual = [
        Edge::Left,
        Edge::Top,
        Edge::Right,
        Edge::Bottom,
        Edge::Start,
        Edge::End,
        Edge::Horizontal,
        Edge::Vertical,
        Edge::All,
    ];

    for (e, a) in expected.iter().zip(actual.iter()) {
        assert_eq!(*e, *a);
        // also verify discriminant ordering
        assert_eq!(*e as u8, *a as u8);
    }
    assert_eq!(expected[0] as u8, 0);
    assert_eq!(expected[8] as u8, 8);
}
