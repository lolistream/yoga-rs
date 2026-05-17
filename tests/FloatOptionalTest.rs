//! Ported from `tests/FloatOptionalTest.cpp` (upstream).
//! Tests `numeric::FloatOptional` semantics.
//!
//! `clippy::neg_cmp_op_on_partial_ord` is silenced for this file because
//! the upstream test suite intentionally asserts on the negated form
//! (`!(empty() <= zero())`) of every comparison operator to lock in the
//! NaN/undefined semantics of each individual operator. Rewriting to
//! `partial_cmp().is_none()` would change *what* is under test (the
//! operator vs the `PartialOrd` impl) and lose coverage on the NaN
//! short-circuit behavior of `<`, `<=`, `>`, `>=` themselves.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use yoga::{float_is_undefined, FloatOptional, YG_UNDEFINED};

fn empty() -> FloatOptional { FloatOptional::undefined() }
fn zero() -> FloatOptional { FloatOptional::new(0.0) }
fn one() -> FloatOptional { FloatOptional::new(1.0) }
fn positive() -> FloatOptional { FloatOptional::new(1234.5) }
fn negative() -> FloatOptional { FloatOptional::new(-9876.5) }

#[test]
fn value() {
    assert!(float_is_undefined(empty().unwrap()));
    assert_eq!(zero().unwrap(), 0.0_f32);
    assert_eq!(one().unwrap(), 1.0_f32);
    assert_eq!(positive().unwrap(), 1234.5_f32);
    assert_eq!(negative().unwrap(), -9876.5_f32);

    assert!(empty().is_undefined());
    assert!(!zero().is_undefined());
    assert!(!one().is_undefined());
    assert!(!positive().is_undefined());
    assert!(!negative().is_undefined());
}

#[test]
fn equality() {
    assert!(empty() == empty());
    assert!(empty() == FloatOptional::new(YG_UNDEFINED));
    assert!(!(empty() == zero()));
    assert!(!(empty() == negative()));
    assert!(empty() != FloatOptional::new(12.3));

    assert!(zero() == zero());
    assert!(zero() == FloatOptional::new(0.0));
    assert!(!(zero() == positive()));
    assert!(zero() != FloatOptional::new(-5555.5));

    assert!(one() == one());
    assert!(one() == FloatOptional::new(1.0));
    assert!(!(one() == positive()));

    assert!(positive() == positive());
    assert!(positive() == FloatOptional::new(positive().unwrap()));
    assert!(!(positive() == one()));

    assert!(negative() == negative());
    assert!(negative() == FloatOptional::new(negative().unwrap()));
    assert!(!(negative() == zero()));
}

#[test]
fn inequality() {
    assert!(!(empty() != empty()));
    assert!(!(empty() != FloatOptional::new(YG_UNDEFINED)));
    assert!(empty() != zero());
    assert!(empty() != negative());
    assert!(empty() != FloatOptional::new(12.3));

    assert!(!(zero() != zero()));
    assert!(!(zero() != FloatOptional::new(0.0)));
    assert!(zero() != positive());
    assert!(zero() != FloatOptional::new(-5555.5));
}

#[test]
fn greater_than_with_undefined() {
    assert!(!(empty() > empty()));
    assert!(!(empty() > zero()));
    assert!(!(empty() > one()));
    assert!(!(empty() > positive()));
    assert!(!(empty() > negative()));
    assert!(!(zero() > empty()));
    assert!(!(one() > empty()));
    assert!(!(positive() > empty()));
    assert!(!(negative() > empty()));
}

#[test]
fn greater_than() {
    assert!(zero() > negative());
    assert!(!(zero() > zero()));
    assert!(!(zero() > positive()));
    assert!(!(zero() > one()));

    assert!(one() > negative());
    assert!(one() > zero());
    assert!(!(one() > positive()));

    assert!(negative() > FloatOptional::new(f32::NEG_INFINITY));
}

#[test]
fn less_than_with_undefined() {
    assert!(!(empty() < empty()));
    assert!(!(zero() < empty()));
    assert!(!(one() < empty()));
    assert!(!(positive() < empty()));
    assert!(!(negative() < empty()));
    assert!(!(empty() < zero()));
    assert!(!(empty() < one()));
    assert!(!(empty() < positive()));
    assert!(!(empty() < negative()));
}

#[test]
fn less_than() {
    assert!(negative() < zero());
    assert!(!(zero() < zero()));
    assert!(!(positive() < zero()));
    assert!(!(one() < zero()));

    assert!(negative() < one());
    assert!(zero() < one());
    assert!(!(positive() < one()));

    assert!(FloatOptional::new(f32::NEG_INFINITY) < negative());
}

#[test]
fn greater_than_equals_with_undefined() {
    assert!(empty() >= empty());
    assert!(!(empty() >= zero()));
    assert!(!(empty() >= one()));
    assert!(!(empty() >= positive()));
    assert!(!(empty() >= negative()));
    assert!(!(zero() >= empty()));
    assert!(!(one() >= empty()));
    assert!(!(positive() >= empty()));
    assert!(!(negative() >= empty()));
}

#[test]
fn greater_than_equals() {
    assert!(zero() >= negative());
    assert!(zero() >= zero());
    assert!(!(zero() >= positive()));
    assert!(!(zero() >= one()));

    assert!(one() >= negative());
    assert!(one() >= zero());
    assert!(!(one() >= positive()));

    assert!(negative() >= FloatOptional::new(f32::NEG_INFINITY));
}

#[test]
fn less_than_equals_with_undefined() {
    assert!(empty() <= empty());
    assert!(!(zero() <= empty()));
    assert!(!(one() <= empty()));
    assert!(!(positive() <= empty()));
    assert!(!(negative() <= empty()));
    assert!(!(empty() <= zero()));
    assert!(!(empty() <= one()));
    assert!(!(empty() <= positive()));
    assert!(!(empty() <= negative()));
}

#[test]
fn less_than_equals() {
    assert!(negative() <= zero());
    assert!(zero() <= zero());
    assert!(!(positive() <= zero()));
    assert!(!(one() <= zero()));

    assert!(negative() <= one());
    assert!(zero() <= one());
    assert!(!(positive() <= one()));

    assert!(FloatOptional::new(f32::NEG_INFINITY) <= negative());
}

#[test]
fn addition() {
    let n = negative().unwrap();
    let p = positive().unwrap();

    assert_eq!(zero() + one(), one());
    assert_eq!(negative() + positive(), FloatOptional::new(n + p));
    assert_eq!(empty() + zero(), empty());
    assert_eq!(empty() + empty(), empty());
    assert_eq!(negative() + empty(), empty());
}

#[test]
fn max_or_defined() {
    use yoga::numeric::max_or_defined_fo as max_or_defined;
    assert_eq!(max_or_defined(empty(), empty()), empty());
    assert_eq!(max_or_defined(empty(), positive()), positive());
    assert_eq!(max_or_defined(negative(), empty()), negative());
    assert_eq!(
        max_or_defined(negative(), FloatOptional::new(f32::NEG_INFINITY)),
        negative()
    );
    assert_eq!(
        max_or_defined(FloatOptional::new(1.0), FloatOptional::new(1.125)),
        FloatOptional::new(1.125)
    );
}

#[test]
fn unwrap() {
    assert!(float_is_undefined(empty().unwrap()));
    assert_eq!(zero().unwrap(), 0.0_f32);
    assert_eq!(FloatOptional::new(123456.78).unwrap(), 123456.78_f32);
}
