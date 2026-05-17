//! Mirrors `yoga/style/StyleLength.h` and `yoga/style/StyleSizeLength.h`.

use crate::enums::Unit;
use crate::numeric::{is_inf, is_undefined, FloatOptional};
use crate::value::Value;

#[derive(Debug, Copy, Clone)]
pub struct StyleLength {
    value: FloatOptional,
    unit: Unit,
}

impl Default for StyleLength {
    fn default() -> Self {
        Self::undefined()
    }
}

impl StyleLength {
    pub fn points(value: f32) -> Self {
        if is_undefined(value) || is_inf(value) {
            Self::undefined()
        } else {
            Self { value: FloatOptional::new(value), unit: Unit::Point }
        }
    }

    pub fn percent(value: f32) -> Self {
        if is_undefined(value) || is_inf(value) {
            Self::undefined()
        } else {
            Self { value: FloatOptional::new(value), unit: Unit::Percent }
        }
    }

    pub const fn of_auto() -> Self {
        Self { value: FloatOptional::undefined(), unit: Unit::Auto }
    }

    pub const fn undefined() -> Self {
        Self { value: FloatOptional::undefined(), unit: Unit::Undefined }
    }

    #[inline]
    pub fn is_auto(self) -> bool { self.unit == Unit::Auto }
    #[inline]
    pub fn is_undefined(self) -> bool { self.unit == Unit::Undefined }
    #[inline]
    pub fn is_defined(self) -> bool { !self.is_undefined() }
    #[inline]
    pub fn is_points(self) -> bool { self.unit == Unit::Point }
    #[inline]
    pub fn is_percent(self) -> bool { self.unit == Unit::Percent }
    #[inline]
    pub fn value(self) -> FloatOptional { self.value }
    #[inline]
    pub fn unit(self) -> Unit { self.unit }

    pub fn resolve(self, reference_length: f32) -> FloatOptional {
        match self.unit {
            Unit::Point => self.value,
            Unit::Percent => FloatOptional::new(self.value.unwrap() * reference_length * 0.01),
            _ => FloatOptional::undefined(),
        }
    }

    pub fn to_value(self) -> Value {
        Value { value: self.value.unwrap(), unit: self.unit }
    }

    pub fn inexact_equals(self, other: StyleLength) -> bool {
        self.unit == other.unit && crate::numeric::inexact_equals_fo(self.value, other.value)
    }
}

impl PartialEq for StyleLength {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value && self.unit == other.unit
    }
}

#[derive(Debug, Copy, Clone)]
pub struct StyleSizeLength {
    value: FloatOptional,
    unit: Unit,
}

impl Default for StyleSizeLength {
    fn default() -> Self {
        Self::undefined()
    }
}

impl StyleSizeLength {
    pub fn points(value: f32) -> Self {
        if is_undefined(value) || is_inf(value) {
            Self::undefined()
        } else {
            Self { value: FloatOptional::new(value), unit: Unit::Point }
        }
    }

    pub fn percent(value: f32) -> Self {
        if is_undefined(value) || is_inf(value) {
            Self::undefined()
        } else {
            Self { value: FloatOptional::new(value), unit: Unit::Percent }
        }
    }

    pub fn stretch_fraction(value: f32) -> Self {
        if is_undefined(value) || is_inf(value) {
            Self::undefined()
        } else {
            Self { value: FloatOptional::new(value), unit: Unit::Stretch }
        }
    }

    pub const fn of_auto() -> Self {
        Self { value: FloatOptional::undefined(), unit: Unit::Auto }
    }
    pub const fn of_max_content() -> Self {
        Self { value: FloatOptional::undefined(), unit: Unit::MaxContent }
    }
    pub const fn of_fit_content() -> Self {
        Self { value: FloatOptional::undefined(), unit: Unit::FitContent }
    }
    pub const fn of_stretch() -> Self {
        Self { value: FloatOptional::undefined(), unit: Unit::Stretch }
    }
    pub const fn undefined() -> Self {
        Self { value: FloatOptional::undefined(), unit: Unit::Undefined }
    }

    #[inline]
    pub fn is_auto(self) -> bool { self.unit == Unit::Auto }
    #[inline]
    pub fn is_max_content(self) -> bool { self.unit == Unit::MaxContent }
    #[inline]
    pub fn is_fit_content(self) -> bool { self.unit == Unit::FitContent }
    #[inline]
    pub fn is_stretch(self) -> bool { self.unit == Unit::Stretch }
    #[inline]
    pub fn is_undefined(self) -> bool { self.unit == Unit::Undefined }
    #[inline]
    pub fn is_defined(self) -> bool { !self.is_undefined() }
    #[inline]
    pub fn is_points(self) -> bool { self.unit == Unit::Point }
    #[inline]
    pub fn is_percent(self) -> bool { self.unit == Unit::Percent }
    #[inline]
    pub fn value(self) -> FloatOptional { self.value }
    #[inline]
    pub fn unit(self) -> Unit { self.unit }

    pub fn resolve(self, reference_length: f32) -> FloatOptional {
        match self.unit {
            Unit::Point => self.value,
            Unit::Percent => FloatOptional::new(self.value.unwrap() * reference_length * 0.01),
            _ => FloatOptional::undefined(),
        }
    }

    /// Like [`resolve`] but also resolves `stretch` against the given
    /// reference length. Used when handling CSS3 intrinsic-size values
    /// (`width: stretch`, `min-width: stretch`, etc.) as a width/height
    /// rather than as a flex-basis (which has different semantics).
    pub fn resolve_size_or_stretch(self, reference_length: f32) -> FloatOptional {
        match self.unit {
            Unit::Point => self.value,
            Unit::Percent => FloatOptional::new(self.value.unwrap() * reference_length * 0.01),
            Unit::Stretch if reference_length.is_finite() && reference_length >= 0.0 => {
                FloatOptional::new(reference_length)
            }
            _ => FloatOptional::undefined(),
        }
    }

    pub fn to_value(self) -> Value {
        Value { value: self.value.unwrap(), unit: self.unit }
    }

    pub fn inexact_equals(self, other: StyleSizeLength) -> bool {
        self.unit == other.unit && crate::numeric::inexact_equals_fo(self.value, other.value)
    }
}

impl PartialEq for StyleSizeLength {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value && self.unit == other.unit
    }
}
