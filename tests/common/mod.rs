//! Helpers shared by ported upstream tests. Mirrors GTest's `ASSERT_FLOAT_EQ`
//! semantics (which uses 4-ULP tolerance — we approximate with a small
//! absolute epsilon, matching yoga's own `inexactEquals` of 0.0001).

#[macro_export]
macro_rules! assert_float_eq {
    ($expected:expr, $actual:expr) => {{
        let e: f32 = $expected as f32;
        let a: f32 = $actual as f32;
        if e.is_nan() {
            assert!(a.is_nan(), "expected NaN, got {}", a);
        } else {
            let diff = (e - a).abs();
            assert!(
                diff <= 0.0001 || (diff / e.abs().max(1.0)) < 1e-5,
                "expected {} got {} (diff {})",
                e, a, diff
            );
        }
    }};
}

#[macro_export]
macro_rules! assert_float_ne {
    ($expected:expr, $actual:expr) => {{
        let e: f32 = $expected as f32;
        let a: f32 = $actual as f32;
        let diff = (e - a).abs();
        assert!(diff > 0.0001, "expected {} != {} (diff {})", e, a, diff);
    }};
}
