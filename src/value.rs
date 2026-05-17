//! Mirrors `yoga/YGValue.h`.

use crate::enums::Unit;

/// Sentinel for "undefined" float value.
pub const YG_UNDEFINED: f32 = f32::NAN;

#[derive(Debug, Copy, Clone)]
pub struct Value {
    pub value: f32,
    pub unit: Unit,
}

impl Value {
    pub const AUTO: Value = Value { value: YG_UNDEFINED, unit: Unit::Auto };
    pub const UNDEFINED: Value = Value { value: YG_UNDEFINED, unit: Unit::Undefined };
    pub const ZERO: Value = Value { value: 0.0, unit: Unit::Point };
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        if self.unit != other.unit {
            return false;
        }
        match self.unit {
            Unit::Undefined
            | Unit::Auto
            | Unit::FitContent
            | Unit::MaxContent
            | Unit::Stretch => true,
            Unit::Point | Unit::Percent => self.value == other.value,
        }
    }
}

impl std::ops::Neg for Value {
    type Output = Value;
    fn neg(self) -> Value {
        Value { value: -self.value, unit: self.unit }
    }
}

#[inline]
pub fn float_is_undefined(value: f32) -> bool {
    value.is_nan()
}
