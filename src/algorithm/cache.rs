//! Mirrors `yoga/algorithm/Cache.{h,cpp}`.

use crate::algorithm::pixel_grid::round_value_to_pixel_grid;
use crate::algorithm::sizing_mode::SizingMode;
use crate::config::Config;
use crate::numeric::{inexact_equals, is_defined};

fn size_is_exact_and_matches_old_measured_size(
    size_mode: SizingMode,
    size: f32,
    last_computed_size: f32,
) -> bool {
    size_mode == SizingMode::StretchFit && inexact_equals(size, last_computed_size)
}

fn old_size_is_max_content_and_still_fits(
    size_mode: SizingMode,
    size: f32,
    last_size_mode: SizingMode,
    last_computed_size: f32,
) -> bool {
    size_mode == SizingMode::FitContent
        && last_size_mode == SizingMode::MaxContent
        && (size >= last_computed_size || inexact_equals(size, last_computed_size))
}

fn new_size_is_stricter_and_still_valid(
    size_mode: SizingMode,
    size: f32,
    last_size_mode: SizingMode,
    last_size: f32,
    last_computed_size: f32,
) -> bool {
    last_size_mode == SizingMode::FitContent
        && size_mode == SizingMode::FitContent
        && is_defined(last_size)
        && is_defined(size)
        && is_defined(last_computed_size)
        && last_size > size
        && (last_computed_size <= size || inexact_equals(size, last_computed_size))
}

#[allow(clippy::too_many_arguments)]
pub fn can_use_cached_measurement(
    width_mode: SizingMode,
    available_width: f32,
    height_mode: SizingMode,
    available_height: f32,
    last_width_mode: SizingMode,
    last_available_width: f32,
    last_height_mode: SizingMode,
    last_available_height: f32,
    last_computed_width: f32,
    last_computed_height: f32,
    margin_row: f32,
    margin_column: f32,
    config: Option<&Config>,
) -> bool {
    if (is_defined(last_computed_height) && last_computed_height < 0.0)
        || (is_defined(last_computed_width) && last_computed_width < 0.0)
    {
        return false;
    }

    let point_scale_factor = config.map(|c| c.point_scale_factor()).unwrap_or(0.0) as f64;
    let use_rounded = config.is_some() && point_scale_factor != 0.0;
    let r = |v: f32| -> f32 {
        if use_rounded {
            round_value_to_pixel_grid(v as f64, point_scale_factor, false, false)
        } else {
            v
        }
    };
    let eff_w = r(available_width);
    let eff_h = r(available_height);
    let eff_lw = r(last_available_width);
    let eff_lh = r(last_available_height);

    let has_same_width_spec = last_width_mode == width_mode && inexact_equals(eff_lw, eff_w);
    let has_same_height_spec = last_height_mode == height_mode && inexact_equals(eff_lh, eff_h);

    let width_is_compatible = has_same_width_spec
        || size_is_exact_and_matches_old_measured_size(
            width_mode,
            available_width - margin_row,
            last_computed_width,
        )
        || old_size_is_max_content_and_still_fits(
            width_mode,
            available_width - margin_row,
            last_width_mode,
            last_computed_width,
        )
        || new_size_is_stricter_and_still_valid(
            width_mode,
            available_width - margin_row,
            last_width_mode,
            last_available_width,
            last_computed_width,
        );
    let height_is_compatible = has_same_height_spec
        || size_is_exact_and_matches_old_measured_size(
            height_mode,
            available_height - margin_column,
            last_computed_height,
        )
        || old_size_is_max_content_and_still_fits(
            height_mode,
            available_height - margin_column,
            last_height_mode,
            last_computed_height,
        )
        || new_size_is_stricter_and_still_valid(
            height_mode,
            available_height - margin_column,
            last_height_mode,
            last_available_height,
            last_computed_height,
        );

    width_is_compatible && height_is_compatible
}
