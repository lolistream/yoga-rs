//! Mirrors `yoga/algorithm/SizingMode.h`.

use crate::enums::MeasureMode;

pub use crate::node::cached_measurement::SizingMode;

pub fn measure_mode_from_sizing_mode(mode: SizingMode) -> MeasureMode {
    crate::node::cached_measurement::measure_mode_from_sizing(mode)
}

pub fn sizing_mode_from_measure_mode(mode: MeasureMode) -> SizingMode {
    crate::node::cached_measurement::sizing_mode_from_measure(mode)
}
