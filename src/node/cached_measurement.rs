//! Mirrors `yoga/node/CachedMeasurement.h`.

use crate::numeric::{is_defined, is_undefined};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum SizingMode {
    StretchFit,
    MaxContent,
    FitContent,
}

use crate::enums::MeasureMode;

pub fn measure_mode_from_sizing(mode: SizingMode) -> MeasureMode {
    match mode {
        SizingMode::StretchFit => MeasureMode::Exactly,
        SizingMode::MaxContent => MeasureMode::Undefined,
        SizingMode::FitContent => MeasureMode::AtMost,
    }
}

pub fn sizing_mode_from_measure(mode: MeasureMode) -> SizingMode {
    match mode {
        MeasureMode::Exactly => SizingMode::StretchFit,
        MeasureMode::Undefined => SizingMode::MaxContent,
        MeasureMode::AtMost => SizingMode::FitContent,
    }
}

#[derive(Debug, Copy, Clone)]
pub struct CachedMeasurement {
    pub available_width: f32,
    pub available_height: f32,
    pub width_sizing_mode: SizingMode,
    pub height_sizing_mode: SizingMode,
    pub computed_width: f32,
    pub computed_height: f32,
}

impl Default for CachedMeasurement {
    fn default() -> Self {
        Self {
            available_width: -1.0,
            available_height: -1.0,
            width_sizing_mode: SizingMode::MaxContent,
            height_sizing_mode: SizingMode::MaxContent,
            computed_width: -1.0,
            computed_height: -1.0,
        }
    }
}

impl PartialEq for CachedMeasurement {
    fn eq(&self, other: &Self) -> bool {
        let mut is_equal = self.width_sizing_mode == other.width_sizing_mode
            && self.height_sizing_mode == other.height_sizing_mode;
        if is_defined(self.available_width) || is_defined(other.available_width) {
            is_equal = is_equal && self.available_width == other.available_width;
        } else {
            is_equal = is_equal && is_undefined(self.available_width) && is_undefined(other.available_width);
        }
        if is_defined(self.available_height) || is_defined(other.available_height) {
            is_equal = is_equal && self.available_height == other.available_height;
        }
        if is_defined(self.computed_width) || is_defined(other.computed_width) {
            is_equal = is_equal && self.computed_width == other.computed_width;
        }
        if is_defined(self.computed_height) || is_defined(other.computed_height) {
            is_equal = is_equal && self.computed_height == other.computed_height;
        }
        is_equal
    }
}
