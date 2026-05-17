//! Mirrors `yoga/numeric/FloatOptional.h`.
//!
//! Wraps an `f32` where NaN represents "undefined".

use super::comparison::{inexact_equals as cmp_inexact_equals, is_defined, is_undefined};

#[derive(Debug, Copy, Clone)]
pub struct FloatOptional {
    value: f32,
}

impl Default for FloatOptional {
    fn default() -> Self {
        Self { value: f32::NAN }
    }
}

impl FloatOptional {
    pub const fn undefined() -> Self {
        Self { value: f32::NAN }
    }

    #[inline]
    pub const fn new(value: f32) -> Self {
        Self { value }
    }

    #[inline]
    pub fn unwrap(self) -> f32 {
        self.value
    }

    #[inline]
    pub fn unwrap_or_default(self, default: f32) -> f32 {
        if self.is_undefined() {
            default
        } else {
            self.value
        }
    }

    /// Alias for `unwrap_or_default` reading more naturally at call sites
    /// where the default really is "zero-equivalent" (e.g. summing for free
    /// space, where an undefined basis contributes nothing).
    #[inline]
    pub fn value_or(self, default: f32) -> f32 {
        self.unwrap_or_default(default)
    }

    #[inline]
    pub fn is_undefined(self) -> bool {
        is_undefined(self.value)
    }

    #[inline]
    pub fn is_defined(self) -> bool {
        is_defined(self.value)
    }
}

impl PartialEq for FloatOptional {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value || (self.is_undefined() && other.is_undefined())
    }
}

impl PartialEq<f32> for FloatOptional {
    fn eq(&self, other: &f32) -> bool {
        *self == FloatOptional::new(*other)
    }
}

impl PartialOrd for FloatOptional {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.value.partial_cmp(&other.value)
    }

    // Upstream semantics: `lhs >= rhs` is `lhs > rhs || lhs == rhs`. For both
    // undefined, == is true (so >= returns true). For comparisons involving
    // NaN otherwise, both > and == are false.
    //
    // The bodies dispatch through `f32::partial_cmp` rather than the more
    // obvious `self >= other` / `self <= other`, because those operators
    // would recurse back into `PartialOrd::ge` / `PartialOrd::le` (which
    // is what we're implementing) and blow the stack. Clippy's
    // `double_comparisons` lint suggests `>=` / `<=` — that suggestion
    // is the bug here, not the fix.
    fn ge(&self, other: &Self) -> bool {
        if self == other {
            return true;
        }
        matches!(
            self.value.partial_cmp(&other.value),
            Some(std::cmp::Ordering::Greater),
        )
    }
    fn le(&self, other: &Self) -> bool {
        if self == other {
            return true;
        }
        matches!(
            self.value.partial_cmp(&other.value),
            Some(std::cmp::Ordering::Less),
        )
    }
    fn gt(&self, other: &Self) -> bool {
        self.value > other.value
    }
    fn lt(&self, other: &Self) -> bool {
        self.value < other.value
    }
}

impl std::ops::Add for FloatOptional {
    type Output = FloatOptional;
    fn add(self, rhs: FloatOptional) -> FloatOptional {
        FloatOptional::new(self.value + rhs.value)
    }
}

#[inline]
pub fn max_or_defined(a: FloatOptional, b: FloatOptional) -> FloatOptional {
    FloatOptional::new(super::comparison::max_or_defined(a.unwrap(), b.unwrap()))
}

#[inline]
pub fn inexact_equals(a: FloatOptional, b: FloatOptional) -> bool {
    cmp_inexact_equals(a.unwrap(), b.unwrap())
}
