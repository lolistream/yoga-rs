//! Mirrors `yoga/node/LayoutResults.{h,cpp}`.

use crate::enums::{Dimension, Direction, PhysicalEdge};
use crate::numeric::FloatOptional;
use crate::node::cached_measurement::CachedMeasurement;
use crate::value::YG_UNDEFINED;

pub const MAX_CACHED_MEASUREMENTS: usize = 8;

#[derive(Debug, Clone)]
pub struct LayoutResults {
    pub computed_flex_basis_generation: u32,
    pub computed_flex_basis: FloatOptional,
    /// The "flex base size" per CSS Flex §9.2: the natural/content size of
    /// the child along its parent's main axis BEFORE min/max clamping is
    /// applied. Used by `distribute_free_space_first_pass` to detect items
    /// whose hypothetical basis was raised by `min-*` (or lowered by `max-*`)
    /// so they can be frozen at the clamped value rather than continuing
    /// to grow / shrink past it. When undefined, the resolver falls back to
    /// `bound_axis_within_min_and_max(computed_flex_basis)` (i.e. assumes
    /// the basis is already at its natural value).
    pub unclamped_flex_basis: FloatOptional,

    pub generation_count: u32,
    pub config_version: u32,
    pub last_owner_direction: Direction,

    pub next_cached_measurements_index: u32,
    pub cached_measurements: [CachedMeasurement; MAX_CACHED_MEASUREMENTS],
    pub cached_layout: CachedMeasurement,

    direction: Direction,
    had_overflow: bool,

    dimensions: [f32; 2],
    measured_dimensions: [f32; 2],
    raw_dimensions: [f32; 2],
    position: [f32; 4],
    margin: [f32; 4],
    border: [f32; 4],
    padding: [f32; 4],
}

impl Default for LayoutResults {
    fn default() -> Self {
        Self {
            computed_flex_basis_generation: 0,
            computed_flex_basis: FloatOptional::undefined(),
            unclamped_flex_basis: FloatOptional::undefined(),
            generation_count: 0,
            config_version: 0,
            last_owner_direction: Direction::Inherit,
            next_cached_measurements_index: 0,
            cached_measurements: [CachedMeasurement::default(); MAX_CACHED_MEASUREMENTS],
            cached_layout: CachedMeasurement::default(),
            direction: Direction::Inherit,
            had_overflow: false,
            dimensions: [YG_UNDEFINED, YG_UNDEFINED],
            measured_dimensions: [YG_UNDEFINED, YG_UNDEFINED],
            raw_dimensions: [YG_UNDEFINED, YG_UNDEFINED],
            position: [0.0; 4],
            margin: [0.0; 4],
            border: [0.0; 4],
            padding: [0.0; 4],
        }
    }
}

impl LayoutResults {
    pub fn direction(&self) -> Direction { self.direction }
    pub fn set_direction(&mut self, direction: Direction) { self.direction = direction; }
    pub fn had_overflow(&self) -> bool { self.had_overflow }
    pub fn set_had_overflow(&mut self, had: bool) { self.had_overflow = had; }

    pub fn dimension(&self, axis: Dimension) -> f32 { self.dimensions[axis as usize] }
    pub fn set_dimension(&mut self, axis: Dimension, v: f32) { self.dimensions[axis as usize] = v; }

    pub fn measured_dimension(&self, axis: Dimension) -> f32 { self.measured_dimensions[axis as usize] }
    pub fn raw_dimension(&self, axis: Dimension) -> f32 { self.raw_dimensions[axis as usize] }

    pub fn set_measured_dimension(&mut self, axis: Dimension, v: f32) { self.measured_dimensions[axis as usize] = v; }
    pub fn set_raw_dimension(&mut self, axis: Dimension, v: f32) { self.raw_dimensions[axis as usize] = v; }

    pub fn position(&self, edge: PhysicalEdge) -> f32 { self.position[edge as usize] }
    pub fn set_position(&mut self, edge: PhysicalEdge, v: f32) { self.position[edge as usize] = v; }

    pub fn margin(&self, edge: PhysicalEdge) -> f32 { self.margin[edge as usize] }
    pub fn set_margin(&mut self, edge: PhysicalEdge, v: f32) { self.margin[edge as usize] = v; }
    pub fn border(&self, edge: PhysicalEdge) -> f32 { self.border[edge as usize] }
    pub fn set_border(&mut self, edge: PhysicalEdge, v: f32) { self.border[edge as usize] = v; }
    pub fn padding(&self, edge: PhysicalEdge) -> f32 { self.padding[edge as usize] }
    pub fn set_padding(&mut self, edge: PhysicalEdge, v: f32) { self.padding[edge as usize] = v; }
}
