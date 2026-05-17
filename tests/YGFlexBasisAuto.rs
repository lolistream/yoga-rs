//! Ported from `yoga-ts/tests/YGFlexBasisAuto.test.ts` (JS-only suite).

mod common;

use yoga::{NodeRef, Unit};

#[test]
fn flex_basis_auto() {
    let root = NodeRef::new();
    assert_eq!(Unit::Auto, root.style_flex_basis().unit);

    root.set_style_flex_basis(10.0);
    assert_eq!(Unit::Point, root.style_flex_basis().unit);
    assert_eq!(10.0, root.style_flex_basis().value);

    root.set_style_flex_basis_auto();
    assert_eq!(Unit::Auto, root.style_flex_basis().unit);
}
