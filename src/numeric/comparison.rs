//! Mirrors `yoga/numeric/Comparison.h`.
//!
//! Yoga uses NaN to represent "undefined", and has hard-coded epsilon for
//! `inexact_equals` of `0.0001`.

#[inline]
pub fn is_undefined(v: f32) -> bool {
    v.is_nan()
}

#[inline]
pub fn is_defined(v: f32) -> bool {
    !v.is_nan()
}

#[inline]
pub fn is_inf(v: f32) -> bool {
    v.is_infinite()
}

#[inline]
pub fn max_or_defined(a: f32, b: f32) -> f32 {
    if is_defined(a) && is_defined(b) {
        a.max(b)
    } else if is_undefined(a) {
        b
    } else {
        a
    }
}

#[inline]
pub fn min_or_defined(a: f32, b: f32) -> f32 {
    if is_defined(a) && is_defined(b) {
        a.min(b)
    } else if is_undefined(a) {
        b
    } else {
        a
    }
}

#[inline]
pub fn inexact_equals(a: f32, b: f32) -> bool {
    if is_defined(a) && is_defined(b) {
        (a - b).abs() < 0.0001
    } else {
        is_undefined(a) && is_undefined(b)
    }
}
