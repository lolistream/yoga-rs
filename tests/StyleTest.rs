//! Ported from `tests/StyleTest.cpp`.

use yoga::{Direction, Edge, FlexDirection, Gutter, Style, StyleLength};

#[test]
fn computed_padding_is_floored() {
    let mut style = Style::new();
    style.set_padding(Edge::All, StyleLength::points(-1.0));
    let padding_start =
        style.compute_inline_start_padding(FlexDirection::Row, Direction::LTR, 0.0);
    assert_eq!(padding_start, 0.0);
}

#[test]
fn computed_border_is_floored() {
    let mut style = Style::new();
    style.set_border(Edge::All, StyleLength::points(-1.0));
    let border_start =
        style.compute_inline_start_border(FlexDirection::Row, Direction::LTR);
    assert_eq!(border_start, 0.0);
}

#[test]
fn computed_gap_is_floored() {
    let mut style = Style::new();
    style.set_gap(Gutter::Column, StyleLength::points(-1.0));
    let gap_between_columns = style.compute_gap_for_axis(FlexDirection::Row, 0.0);
    assert_eq!(gap_between_columns, 0.0);
}

#[test]
fn computed_margin_is_not_floored() {
    let mut style = Style::new();
    style.set_margin(Edge::All, StyleLength::points(-1.0));
    let margin_start =
        style.compute_inline_start_margin(FlexDirection::Row, Direction::LTR, 0.0);
    assert_eq!(margin_start, -1.0);
}
