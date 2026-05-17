//! Mirrors `yoga/style/Style.h`.
//!
//! The original C++ uses a packed StyleValuePool to compress storage of
//! lengths. We use direct StyleLength/StyleSizeLength values for simplicity —
//! semantics are unchanged.

use crate::enums::{
    Align, BoxSizing, Dimension, Direction, Display, Edge, FlexDirection, Gutter, Justify,
    Overflow, PhysicalEdge, PositionType, Wrap,
};
use crate::numeric::{max_or_defined_fo as max_or_defined, FloatOptional};
use crate::style::length::{StyleLength, StyleSizeLength};

pub const DEFAULT_FLEX_GROW: f32 = 0.0;
pub const DEFAULT_FLEX_SHRINK: f32 = 0.0;
pub const WEB_DEFAULT_FLEX_SHRINK: f32 = 1.0;

#[derive(Debug, Clone)]
pub struct Style {
    direction: Direction,
    flex_direction: FlexDirection,
    justify_content: Justify,
    justify_items: Justify,
    justify_self: Justify,
    align_content: Align,
    align_items: Align,
    align_self: Align,
    position_type: PositionType,
    flex_wrap: Wrap,
    overflow: Overflow,
    display: Display,
    box_sizing: BoxSizing,

    flex: FloatOptional,
    flex_grow: FloatOptional,
    flex_shrink: FloatOptional,
    flex_basis: StyleSizeLength,
    margin: [StyleLength; 9],
    position: [StyleLength; 9],
    padding: [StyleLength; 9],
    border: [StyleLength; 9],
    gap: [StyleLength; 3],
    dimensions: [StyleSizeLength; 2],
    min_dimensions: [StyleSizeLength; 2],
    max_dimensions: [StyleSizeLength; 2],
    aspect_ratio: FloatOptional,
    // Position can be "auto" — track per-edge auto bit.
    position_auto: [bool; 9],
}

impl Default for Style {
    fn default() -> Self {
        Self {
            direction: Direction::Inherit,
            flex_direction: FlexDirection::Column,
            justify_content: Justify::FlexStart,
            justify_items: Justify::Stretch,
            justify_self: Justify::Auto,
            align_content: Align::FlexStart,
            align_items: Align::Stretch,
            align_self: Align::Auto,
            position_type: PositionType::Relative,
            flex_wrap: Wrap::NoWrap,
            overflow: Overflow::Visible,
            display: Display::Flex,
            box_sizing: BoxSizing::BorderBox,

            flex: FloatOptional::undefined(),
            flex_grow: FloatOptional::undefined(),
            flex_shrink: FloatOptional::undefined(),
            flex_basis: StyleSizeLength::of_auto(),
            margin: [StyleLength::undefined(); 9],
            position: [StyleLength::undefined(); 9],
            padding: [StyleLength::undefined(); 9],
            border: [StyleLength::undefined(); 9],
            gap: [StyleLength::undefined(); 3],
            dimensions: [StyleSizeLength::of_auto(); 2],
            min_dimensions: [StyleSizeLength::undefined(); 2],
            max_dimensions: [StyleSizeLength::undefined(); 2],
            aspect_ratio: FloatOptional::undefined(),
            position_auto: [false; 9],
        }
    }
}

impl Style {
    pub fn new() -> Self {
        Self::default()
    }

    // ---- scalar getters/setters ----

    pub fn direction(&self) -> Direction { self.direction }
    pub fn set_direction(&mut self, v: Direction) { self.direction = v; }
    pub fn flex_direction(&self) -> FlexDirection { self.flex_direction }
    pub fn set_flex_direction(&mut self, v: FlexDirection) { self.flex_direction = v; }
    pub fn justify_content(&self) -> Justify { self.justify_content }
    pub fn set_justify_content(&mut self, v: Justify) { self.justify_content = v; }
    pub fn justify_items(&self) -> Justify { self.justify_items }
    pub fn set_justify_items(&mut self, v: Justify) { self.justify_items = v; }
    pub fn justify_self(&self) -> Justify { self.justify_self }
    pub fn set_justify_self(&mut self, v: Justify) { self.justify_self = v; }
    pub fn align_content(&self) -> Align { self.align_content }
    pub fn set_align_content(&mut self, v: Align) { self.align_content = v; }
    pub fn align_items(&self) -> Align { self.align_items }
    pub fn set_align_items(&mut self, v: Align) { self.align_items = v; }
    pub fn align_self(&self) -> Align { self.align_self }
    pub fn set_align_self(&mut self, v: Align) { self.align_self = v; }
    pub fn position_type(&self) -> PositionType { self.position_type }
    pub fn set_position_type(&mut self, v: PositionType) { self.position_type = v; }
    pub fn flex_wrap(&self) -> Wrap { self.flex_wrap }
    pub fn set_flex_wrap(&mut self, v: Wrap) { self.flex_wrap = v; }
    pub fn overflow(&self) -> Overflow { self.overflow }
    pub fn set_overflow(&mut self, v: Overflow) { self.overflow = v; }
    pub fn display(&self) -> Display { self.display }
    pub fn set_display(&mut self, v: Display) { self.display = v; }
    pub fn box_sizing(&self) -> BoxSizing { self.box_sizing }
    pub fn set_box_sizing(&mut self, v: BoxSizing) { self.box_sizing = v; }

    pub fn flex(&self) -> FloatOptional { self.flex }
    pub fn set_flex(&mut self, v: FloatOptional) { self.flex = v; }
    pub fn flex_grow(&self) -> FloatOptional { self.flex_grow }
    pub fn set_flex_grow(&mut self, v: FloatOptional) { self.flex_grow = v; }
    pub fn flex_shrink(&self) -> FloatOptional { self.flex_shrink }
    pub fn set_flex_shrink(&mut self, v: FloatOptional) { self.flex_shrink = v; }
    pub fn flex_basis(&self) -> StyleSizeLength { self.flex_basis }
    pub fn set_flex_basis(&mut self, v: StyleSizeLength) { self.flex_basis = v; }

    pub fn aspect_ratio(&self) -> FloatOptional { self.aspect_ratio }
    pub fn set_aspect_ratio(&mut self, v: FloatOptional) {
        // Degenerate aspect ratios act as auto. See
        // https://drafts.csswg.org/css-sizing-4/#valdef-aspect-ratio-ratio
        let degenerate = v == FloatOptional::new(0.0) || v.unwrap().is_infinite();
        self.aspect_ratio = if degenerate { FloatOptional::undefined() } else { v };
    }

    pub fn margin(&self, edge: Edge) -> StyleLength { self.margin[edge.as_usize()] }
    pub fn set_margin(&mut self, edge: Edge, v: StyleLength) { self.margin[edge.as_usize()] = v; }
    pub fn position(&self, edge: Edge) -> StyleLength { self.position[edge.as_usize()] }
    pub fn set_position(&mut self, edge: Edge, v: StyleLength) {
        self.position[edge.as_usize()] = v;
        self.position_auto[edge.as_usize()] = false;
    }
    pub fn set_position_auto(&mut self, edge: Edge) {
        self.position[edge.as_usize()] = StyleLength::undefined();
        self.position_auto[edge.as_usize()] = true;
    }
    pub fn padding(&self, edge: Edge) -> StyleLength { self.padding[edge.as_usize()] }
    pub fn set_padding(&mut self, edge: Edge, v: StyleLength) { self.padding[edge.as_usize()] = v; }
    pub fn border(&self, edge: Edge) -> StyleLength { self.border[edge.as_usize()] }
    pub fn set_border(&mut self, edge: Edge, v: StyleLength) { self.border[edge.as_usize()] = v; }
    pub fn gap(&self, gutter: Gutter) -> StyleLength { self.gap[gutter.as_usize()] }
    pub fn set_gap(&mut self, gutter: Gutter, v: StyleLength) { self.gap[gutter.as_usize()] = v; }

    pub fn dimension(&self, axis: Dimension) -> StyleSizeLength {
        self.dimensions[axis.as_usize()]
    }
    pub fn set_dimension(&mut self, axis: Dimension, v: StyleSizeLength) {
        self.dimensions[axis.as_usize()] = v;
    }
    pub fn min_dimension(&self, axis: Dimension) -> StyleSizeLength {
        self.min_dimensions[axis.as_usize()]
    }
    pub fn set_min_dimension(&mut self, axis: Dimension, v: StyleSizeLength) {
        self.min_dimensions[axis.as_usize()] = v;
    }
    pub fn max_dimension(&self, axis: Dimension) -> StyleSizeLength {
        self.max_dimensions[axis.as_usize()]
    }
    pub fn set_max_dimension(&mut self, axis: Dimension, v: StyleSizeLength) {
        self.max_dimensions[axis.as_usize()] = v;
    }

    pub fn resolved_min_dimension(
        &self,
        direction: Direction,
        axis: Dimension,
        reference_length: f32,
        owner_width: f32,
    ) -> FloatOptional {
        let v = self.min_dimensions[axis.as_usize()];
        if v.is_undefined() {
            return FloatOptional::undefined();
        }
        // CSS3 `min-width: stretch` / `min-height: stretch` resolve to the
        // containing block's size.
        let value = v.resolve_size_or_stretch(reference_length);
        if self.box_sizing == BoxSizing::BorderBox || !value.is_defined() {
            return value;
        }
        let pb = FloatOptional::new(self.compute_padding_and_border_for_dimension(
            direction, axis, owner_width,
        ));
        value + if pb.is_defined() { pb } else { FloatOptional::new(0.0) }
    }

    pub fn resolved_max_dimension(
        &self,
        direction: Direction,
        axis: Dimension,
        reference_length: f32,
        owner_width: f32,
    ) -> FloatOptional {
        let v = self.max_dimensions[axis.as_usize()];
        if v.is_undefined() {
            return FloatOptional::undefined();
        }
        let value = v.resolve_size_or_stretch(reference_length);
        if self.box_sizing == BoxSizing::BorderBox || !value.is_defined() {
            return value;
        }
        let pb = FloatOptional::new(self.compute_padding_and_border_for_dimension(
            direction, axis, owner_width,
        ));
        value + if pb.is_defined() { pb } else { FloatOptional::new(0.0) }
    }

    pub fn horizontal_insets_defined(&self) -> bool {
        self.position[Edge::Left.as_usize()].is_defined()
            || self.position[Edge::Right.as_usize()].is_defined()
            || self.position[Edge::All.as_usize()].is_defined()
            || self.position[Edge::Horizontal.as_usize()].is_defined()
            || self.position[Edge::Start.as_usize()].is_defined()
            || self.position[Edge::End.as_usize()].is_defined()
    }
    pub fn vertical_insets_defined(&self) -> bool {
        self.position[Edge::Top.as_usize()].is_defined()
            || self.position[Edge::Bottom.as_usize()].is_defined()
            || self.position[Edge::All.as_usize()].is_defined()
            || self.position[Edge::Vertical.as_usize()].is_defined()
    }

    // ---- Edge resolution (LTR/RTL etc.) ----

    fn compute_left_edge(edges: &[StyleLength; 9], layout_direction: Direction) -> StyleLength {
        if layout_direction == Direction::LTR && edges[Edge::Start.as_usize()].is_defined() {
            edges[Edge::Start.as_usize()]
        } else if layout_direction == Direction::RTL && edges[Edge::End.as_usize()].is_defined() {
            edges[Edge::End.as_usize()]
        } else if edges[Edge::Left.as_usize()].is_defined() {
            edges[Edge::Left.as_usize()]
        } else if edges[Edge::Horizontal.as_usize()].is_defined() {
            edges[Edge::Horizontal.as_usize()]
        } else {
            edges[Edge::All.as_usize()]
        }
    }
    fn compute_top_edge(edges: &[StyleLength; 9]) -> StyleLength {
        if edges[Edge::Top.as_usize()].is_defined() {
            edges[Edge::Top.as_usize()]
        } else if edges[Edge::Vertical.as_usize()].is_defined() {
            edges[Edge::Vertical.as_usize()]
        } else {
            edges[Edge::All.as_usize()]
        }
    }
    fn compute_right_edge(edges: &[StyleLength; 9], layout_direction: Direction) -> StyleLength {
        if layout_direction == Direction::LTR && edges[Edge::End.as_usize()].is_defined() {
            edges[Edge::End.as_usize()]
        } else if layout_direction == Direction::RTL && edges[Edge::Start.as_usize()].is_defined() {
            edges[Edge::Start.as_usize()]
        } else if edges[Edge::Right.as_usize()].is_defined() {
            edges[Edge::Right.as_usize()]
        } else if edges[Edge::Horizontal.as_usize()].is_defined() {
            edges[Edge::Horizontal.as_usize()]
        } else {
            edges[Edge::All.as_usize()]
        }
    }
    fn compute_bottom_edge(edges: &[StyleLength; 9]) -> StyleLength {
        if edges[Edge::Bottom.as_usize()].is_defined() {
            edges[Edge::Bottom.as_usize()]
        } else if edges[Edge::Vertical.as_usize()].is_defined() {
            edges[Edge::Vertical.as_usize()]
        } else {
            edges[Edge::All.as_usize()]
        }
    }

    fn compute_position(&self, edge: PhysicalEdge, direction: Direction) -> StyleLength {
        match edge {
            PhysicalEdge::Left => Self::compute_left_edge(&self.position, direction),
            PhysicalEdge::Top => Self::compute_top_edge(&self.position),
            PhysicalEdge::Right => Self::compute_right_edge(&self.position, direction),
            PhysicalEdge::Bottom => Self::compute_bottom_edge(&self.position),
        }
    }
    fn compute_position_is_auto(&self, edge: PhysicalEdge, direction: Direction) -> bool {
        let (idx_primary, idx_alt) = match edge {
            PhysicalEdge::Left => (
                if direction == Direction::LTR { Edge::Start } else { Edge::End },
                Edge::Left,
            ),
            PhysicalEdge::Right => (
                if direction == Direction::LTR { Edge::End } else { Edge::Start },
                Edge::Right,
            ),
            PhysicalEdge::Top => (Edge::Top, Edge::Top),
            PhysicalEdge::Bottom => (Edge::Bottom, Edge::Bottom),
        };
        // Check all relevant edges to see if any has 'auto' set
        if self.position_auto[idx_primary.as_usize()] {
            return true;
        }
        if idx_primary != idx_alt && self.position_auto[idx_alt.as_usize()] {
            return true;
        }
        // Horizontal/Vertical/All shorthand
        let shorthand = match edge {
            PhysicalEdge::Left | PhysicalEdge::Right => Edge::Horizontal,
            PhysicalEdge::Top | PhysicalEdge::Bottom => Edge::Vertical,
        };
        if self.position_auto[shorthand.as_usize()] {
            return true;
        }
        if self.position_auto[Edge::All.as_usize()] {
            return true;
        }
        false
    }
    fn compute_margin(&self, edge: PhysicalEdge, direction: Direction) -> StyleLength {
        match edge {
            PhysicalEdge::Left => Self::compute_left_edge(&self.margin, direction),
            PhysicalEdge::Top => Self::compute_top_edge(&self.margin),
            PhysicalEdge::Right => Self::compute_right_edge(&self.margin, direction),
            PhysicalEdge::Bottom => Self::compute_bottom_edge(&self.margin),
        }
    }
    fn compute_padding(&self, edge: PhysicalEdge, direction: Direction) -> StyleLength {
        match edge {
            PhysicalEdge::Left => Self::compute_left_edge(&self.padding, direction),
            PhysicalEdge::Top => Self::compute_top_edge(&self.padding),
            PhysicalEdge::Right => Self::compute_right_edge(&self.padding, direction),
            PhysicalEdge::Bottom => Self::compute_bottom_edge(&self.padding),
        }
    }
    fn compute_border(&self, edge: PhysicalEdge, direction: Direction) -> StyleLength {
        match edge {
            PhysicalEdge::Left => Self::compute_left_edge(&self.border, direction),
            PhysicalEdge::Top => Self::compute_top_edge(&self.border),
            PhysicalEdge::Right => Self::compute_right_edge(&self.border, direction),
            PhysicalEdge::Bottom => Self::compute_bottom_edge(&self.border),
        }
    }

    pub fn is_flex_start_position_defined(&self, axis: FlexDirection, direction: Direction) -> bool {
        self.compute_position(axis.flex_start_edge(), direction).is_defined()
    }
    pub fn is_flex_start_position_auto(&self, axis: FlexDirection, direction: Direction) -> bool {
        self.compute_position_is_auto(axis.flex_start_edge(), direction)
    }
    pub fn is_inline_start_position_defined(&self, axis: FlexDirection, direction: Direction) -> bool {
        self.compute_position(axis.inline_start_edge(direction), direction).is_defined()
    }
    pub fn is_inline_start_position_auto(&self, axis: FlexDirection, direction: Direction) -> bool {
        self.compute_position_is_auto(axis.inline_start_edge(direction), direction)
    }
    pub fn is_flex_end_position_defined(&self, axis: FlexDirection, direction: Direction) -> bool {
        self.compute_position(axis.flex_end_edge(), direction).is_defined()
    }
    pub fn is_flex_end_position_auto(&self, axis: FlexDirection, direction: Direction) -> bool {
        self.compute_position_is_auto(axis.flex_end_edge(), direction)
    }
    pub fn is_inline_end_position_defined(&self, axis: FlexDirection, direction: Direction) -> bool {
        self.compute_position(axis.inline_end_edge(direction), direction).is_defined()
    }
    pub fn is_inline_end_position_auto(&self, axis: FlexDirection, direction: Direction) -> bool {
        self.compute_position_is_auto(axis.inline_end_edge(direction), direction)
    }

    pub fn compute_flex_start_position(&self, axis: FlexDirection, direction: Direction, axis_size: f32) -> f32 {
        self.compute_position(axis.flex_start_edge(), direction).resolve(axis_size).unwrap_or_default(0.0)
    }
    pub fn compute_inline_start_position(&self, axis: FlexDirection, direction: Direction, axis_size: f32) -> f32 {
        self.compute_position(axis.inline_start_edge(direction), direction).resolve(axis_size).unwrap_or_default(0.0)
    }
    pub fn compute_flex_end_position(&self, axis: FlexDirection, direction: Direction, axis_size: f32) -> f32 {
        self.compute_position(axis.flex_end_edge(), direction).resolve(axis_size).unwrap_or_default(0.0)
    }
    pub fn compute_inline_end_position(&self, axis: FlexDirection, direction: Direction, axis_size: f32) -> f32 {
        self.compute_position(axis.inline_end_edge(direction), direction).resolve(axis_size).unwrap_or_default(0.0)
    }

    pub fn compute_flex_start_margin(&self, axis: FlexDirection, direction: Direction, width: f32) -> f32 {
        self.compute_margin(axis.flex_start_edge(), direction).resolve(width).unwrap_or_default(0.0)
    }
    pub fn compute_inline_start_margin(&self, axis: FlexDirection, direction: Direction, width: f32) -> f32 {
        self.compute_margin(axis.inline_start_edge(direction), direction).resolve(width).unwrap_or_default(0.0)
    }
    pub fn compute_flex_end_margin(&self, axis: FlexDirection, direction: Direction, width: f32) -> f32 {
        self.compute_margin(axis.flex_end_edge(), direction).resolve(width).unwrap_or_default(0.0)
    }
    pub fn compute_inline_end_margin(&self, axis: FlexDirection, direction: Direction, width: f32) -> f32 {
        self.compute_margin(axis.inline_end_edge(direction), direction).resolve(width).unwrap_or_default(0.0)
    }

    pub fn compute_flex_start_border(&self, axis: FlexDirection, direction: Direction) -> f32 {
        max_or_defined(
            FloatOptional::new(self.compute_border(axis.flex_start_edge(), direction).resolve(0.0).unwrap()),
            FloatOptional::new(0.0),
        ).unwrap()
    }
    pub fn compute_inline_start_border(&self, axis: FlexDirection, direction: Direction) -> f32 {
        max_or_defined(
            FloatOptional::new(self.compute_border(axis.inline_start_edge(direction), direction).resolve(0.0).unwrap()),
            FloatOptional::new(0.0),
        ).unwrap()
    }
    pub fn compute_flex_end_border(&self, axis: FlexDirection, direction: Direction) -> f32 {
        max_or_defined(
            FloatOptional::new(self.compute_border(axis.flex_end_edge(), direction).resolve(0.0).unwrap()),
            FloatOptional::new(0.0),
        ).unwrap()
    }
    pub fn compute_inline_end_border(&self, axis: FlexDirection, direction: Direction) -> f32 {
        max_or_defined(
            FloatOptional::new(self.compute_border(axis.inline_end_edge(direction), direction).resolve(0.0).unwrap()),
            FloatOptional::new(0.0),
        ).unwrap()
    }

    pub fn compute_flex_start_padding(&self, axis: FlexDirection, direction: Direction, width: f32) -> f32 {
        max_or_defined(
            self.compute_padding(axis.flex_start_edge(), direction).resolve(width),
            FloatOptional::new(0.0),
        ).unwrap()
    }
    pub fn compute_inline_start_padding(&self, axis: FlexDirection, direction: Direction, width: f32) -> f32 {
        max_or_defined(
            self.compute_padding(axis.inline_start_edge(direction), direction).resolve(width),
            FloatOptional::new(0.0),
        ).unwrap()
    }
    pub fn compute_flex_end_padding(&self, axis: FlexDirection, direction: Direction, width: f32) -> f32 {
        max_or_defined(
            self.compute_padding(axis.flex_end_edge(), direction).resolve(width),
            FloatOptional::new(0.0),
        ).unwrap()
    }
    pub fn compute_inline_end_padding(&self, axis: FlexDirection, direction: Direction, width: f32) -> f32 {
        max_or_defined(
            self.compute_padding(axis.inline_end_edge(direction), direction).resolve(width),
            FloatOptional::new(0.0),
        ).unwrap()
    }

    pub fn compute_inline_start_padding_and_border(&self, axis: FlexDirection, direction: Direction, width: f32) -> f32 {
        self.compute_inline_start_padding(axis, direction, width) + self.compute_inline_start_border(axis, direction)
    }
    pub fn compute_flex_start_padding_and_border(&self, axis: FlexDirection, direction: Direction, width: f32) -> f32 {
        self.compute_flex_start_padding(axis, direction, width) + self.compute_flex_start_border(axis, direction)
    }
    pub fn compute_inline_end_padding_and_border(&self, axis: FlexDirection, direction: Direction, width: f32) -> f32 {
        self.compute_inline_end_padding(axis, direction, width) + self.compute_inline_end_border(axis, direction)
    }
    pub fn compute_flex_end_padding_and_border(&self, axis: FlexDirection, direction: Direction, width: f32) -> f32 {
        self.compute_flex_end_padding(axis, direction, width) + self.compute_flex_end_border(axis, direction)
    }

    pub fn compute_padding_and_border_for_dimension(&self, direction: Direction, dimension: Dimension, width: f32) -> f32 {
        let axis = if dimension == Dimension::Width { FlexDirection::Row } else { FlexDirection::Column };
        self.compute_flex_start_padding_and_border(axis, direction, width)
            + self.compute_flex_end_padding_and_border(axis, direction, width)
    }

    pub fn compute_border_for_axis(&self, axis: FlexDirection) -> f32 {
        self.compute_inline_start_border(axis, Direction::LTR)
            + self.compute_inline_end_border(axis, Direction::LTR)
    }

    pub fn compute_margin_for_axis(&self, axis: FlexDirection, width: f32) -> f32 {
        // Hardcoded LTR since margin sum is direction-independent.
        self.compute_inline_start_margin(axis, Direction::LTR, width)
            + self.compute_inline_end_margin(axis, Direction::LTR, width)
    }

    fn compute_column_gap(&self) -> StyleLength {
        if self.gap[Gutter::Column.as_usize()].is_defined() {
            self.gap[Gutter::Column.as_usize()]
        } else {
            self.gap[Gutter::All.as_usize()]
        }
    }
    fn compute_row_gap(&self) -> StyleLength {
        if self.gap[Gutter::Row.as_usize()].is_defined() {
            self.gap[Gutter::Row.as_usize()]
        } else {
            self.gap[Gutter::All.as_usize()]
        }
    }

    pub fn compute_gap_for_axis(&self, axis: FlexDirection, owner_size: f32) -> f32 {
        let gap = if axis.is_row() { self.compute_column_gap() } else { self.compute_row_gap() };
        max_or_defined(gap.resolve(owner_size), FloatOptional::new(0.0)).unwrap()
    }
    pub fn compute_gap_for_dimension(&self, dimension: Dimension, owner_size: f32) -> f32 {
        let gap = if dimension == Dimension::Width { self.compute_column_gap() } else { self.compute_row_gap() };
        max_or_defined(gap.resolve(owner_size), FloatOptional::new(0.0)).unwrap()
    }

    pub fn flex_start_margin_is_auto(&self, axis: FlexDirection, direction: Direction) -> bool {
        self.compute_margin(axis.flex_start_edge(), direction).is_auto()
    }
    pub fn flex_end_margin_is_auto(&self, axis: FlexDirection, direction: Direction) -> bool {
        self.compute_margin(axis.flex_end_edge(), direction).is_auto()
    }
    pub fn inline_start_margin_is_auto(&self, axis: FlexDirection, direction: Direction) -> bool {
        self.compute_margin(axis.inline_start_edge(direction), direction).is_auto()
    }
    pub fn inline_end_margin_is_auto(&self, axis: FlexDirection, direction: Direction) -> bool {
        self.compute_margin(axis.inline_end_edge(direction), direction).is_auto()
    }
}

impl PartialEq for Style {
    fn eq(&self, other: &Self) -> bool {
        self.direction == other.direction
            && self.flex_direction == other.flex_direction
            && self.justify_content == other.justify_content
            && self.justify_items == other.justify_items
            && self.justify_self == other.justify_self
            && self.align_content == other.align_content
            && self.align_items == other.align_items
            && self.align_self == other.align_self
            && self.position_type == other.position_type
            && self.flex_wrap == other.flex_wrap
            && self.overflow == other.overflow
            && self.display == other.display
            && self.box_sizing == other.box_sizing
            && self.flex == other.flex
            && self.flex_grow == other.flex_grow
            && self.flex_shrink == other.flex_shrink
            && self.flex_basis == other.flex_basis
            && self.margin == other.margin
            && self.position == other.position
            && self.padding == other.padding
            && self.border == other.border
            && self.gap == other.gap
            && self.dimensions == other.dimensions
            && self.min_dimensions == other.min_dimensions
            && self.max_dimensions == other.max_dimensions
            && self.aspect_ratio == other.aspect_ratio
    }
}

