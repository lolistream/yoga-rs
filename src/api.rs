//! High-level Rust API that mirrors upstream's C functions. Provides
//! `NodeRef::style_*` helpers + free functions named after `YGNode*` for
//! direct use in ported tests.

use crate::enums::{
    Align, BoxSizing, Dimension, Direction, Display, Edge, FlexDirection, Gutter, Justify,
    NodeType, Overflow, PositionType, Wrap,
};
use crate::node::NodeRef;
use crate::numeric::FloatOptional;
use crate::style::{StyleLength, StyleSizeLength};
use crate::value::Value;

impl NodeRef {
    // ---- Style scalar setters ----
    pub fn set_style_direction(&self, v: Direction) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_direction(v); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_direction(&self) -> Direction { self.borrow().style.direction() }

    pub fn set_style_flex_direction(&self, v: FlexDirection) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_flex_direction(v); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_flex_direction(&self) -> FlexDirection { self.borrow().style.flex_direction() }

    pub fn set_style_justify_content(&self, v: Justify) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_justify_content(v); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_justify_content(&self) -> Justify { self.borrow().style.justify_content() }
    pub fn set_style_justify_items(&self, v: Justify) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_justify_items(v); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_justify_items(&self) -> Justify { self.borrow().style.justify_items() }
    pub fn set_style_justify_self(&self, v: Justify) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_justify_self(v); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_justify_self(&self) -> Justify { self.borrow().style.justify_self() }

    pub fn set_style_align_content(&self, v: Align) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_align_content(v); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_align_content(&self) -> Align { self.borrow().style.align_content() }
    pub fn set_style_align_items(&self, v: Align) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_align_items(v); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_align_items(&self) -> Align { self.borrow().style.align_items() }
    pub fn set_style_align_self(&self, v: Align) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_align_self(v); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_align_self(&self) -> Align { self.borrow().style.align_self() }

    pub fn set_style_position_type(&self, v: PositionType) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_position_type(v); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_position_type(&self) -> PositionType { self.borrow().style.position_type() }
    pub fn set_style_flex_wrap(&self, v: Wrap) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_flex_wrap(v); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_flex_wrap(&self) -> Wrap { self.borrow().style.flex_wrap() }
    pub fn set_style_overflow(&self, v: Overflow) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_overflow(v); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_overflow(&self) -> Overflow { self.borrow().style.overflow() }
    pub fn set_style_display(&self, v: Display) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_display(v); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_display(&self) -> Display { self.borrow().style.display() }
    pub fn set_style_box_sizing(&self, v: BoxSizing) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_box_sizing(v); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_box_sizing(&self) -> BoxSizing { self.borrow().style.box_sizing() }

    // ---- flex ----
    pub fn set_style_flex(&self, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_flex(FloatOptional::new(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_flex(&self) -> f32 { self.borrow().style.flex().unwrap_or_default(f32::NAN) }
    pub fn set_style_flex_grow(&self, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_flex_grow(FloatOptional::new(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_flex_grow(&self) -> f32 { let v = self.borrow().style.flex_grow(); if v.is_undefined() { crate::style::DEFAULT_FLEX_GROW } else { v.unwrap() } }
    pub fn set_style_flex_shrink(&self, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_flex_shrink(FloatOptional::new(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_flex_shrink(&self) -> f32 {
        let v = self.borrow().style.flex_shrink();
        if v.is_undefined() {
            if self.config().borrow().use_web_defaults() { crate::style::WEB_DEFAULT_FLEX_SHRINK } else { crate::style::DEFAULT_FLEX_SHRINK }
        } else { v.unwrap() }
    }

    // ---- flex basis ----
    pub fn set_style_flex_basis(&self, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_flex_basis(StyleSizeLength::points(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_flex_basis_percent(&self, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_flex_basis(StyleSizeLength::percent(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_flex_basis_auto(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_flex_basis(StyleSizeLength::of_auto()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_flex_basis_max_content(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_flex_basis(StyleSizeLength::of_max_content()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_flex_basis_fit_content(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_flex_basis(StyleSizeLength::of_fit_content()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_flex_basis_stretch(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_flex_basis(StyleSizeLength::of_stretch()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_flex_basis(&self) -> Value { self.borrow().style.flex_basis().to_value() }

    // ---- aspect ratio ----
    pub fn set_style_aspect_ratio(&self, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_aspect_ratio(FloatOptional::new(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_aspect_ratio(&self) -> f32 { self.borrow().style.aspect_ratio().unwrap_or_default(f32::NAN) }

    // ---- width/height ----
    pub fn set_style_width(&self, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_dimension(Dimension::Width, StyleSizeLength::points(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_width_percent(&self, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_dimension(Dimension::Width, StyleSizeLength::percent(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_width_auto(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_dimension(Dimension::Width, StyleSizeLength::of_auto()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_width_max_content(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_dimension(Dimension::Width, StyleSizeLength::of_max_content()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_width_fit_content(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_dimension(Dimension::Width, StyleSizeLength::of_fit_content()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_width_stretch(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_dimension(Dimension::Width, StyleSizeLength::of_stretch()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_width(&self) -> Value { self.borrow().style.dimension(Dimension::Width).to_value() }

    pub fn set_style_height(&self, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_dimension(Dimension::Height, StyleSizeLength::points(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_height_percent(&self, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_dimension(Dimension::Height, StyleSizeLength::percent(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_height_auto(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_dimension(Dimension::Height, StyleSizeLength::of_auto()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_height_max_content(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_dimension(Dimension::Height, StyleSizeLength::of_max_content()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_height_fit_content(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_dimension(Dimension::Height, StyleSizeLength::of_fit_content()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_height_stretch(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_dimension(Dimension::Height, StyleSizeLength::of_stretch()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_height(&self) -> Value { self.borrow().style.dimension(Dimension::Height).to_value() }

    // ---- min/max dims ----
    pub fn set_style_min_width(&self, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_min_dimension(Dimension::Width, StyleSizeLength::points(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_min_width_percent(&self, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_min_dimension(Dimension::Width, StyleSizeLength::percent(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_min_width_max_content(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_min_dimension(Dimension::Width, StyleSizeLength::of_max_content()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_min_width_fit_content(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_min_dimension(Dimension::Width, StyleSizeLength::of_fit_content()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_min_width_stretch(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_min_dimension(Dimension::Width, StyleSizeLength::of_stretch()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_min_width(&self) -> Value { self.borrow().style.min_dimension(Dimension::Width).to_value() }

    pub fn set_style_min_height(&self, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_min_dimension(Dimension::Height, StyleSizeLength::points(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_min_height_percent(&self, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_min_dimension(Dimension::Height, StyleSizeLength::percent(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_min_height_max_content(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_min_dimension(Dimension::Height, StyleSizeLength::of_max_content()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_min_height_fit_content(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_min_dimension(Dimension::Height, StyleSizeLength::of_fit_content()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_min_height_stretch(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_min_dimension(Dimension::Height, StyleSizeLength::of_stretch()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_min_height(&self) -> Value { self.borrow().style.min_dimension(Dimension::Height).to_value() }

    pub fn set_style_max_width(&self, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_max_dimension(Dimension::Width, StyleSizeLength::points(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_max_width_percent(&self, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_max_dimension(Dimension::Width, StyleSizeLength::percent(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_max_width_max_content(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_max_dimension(Dimension::Width, StyleSizeLength::of_max_content()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_max_width_fit_content(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_max_dimension(Dimension::Width, StyleSizeLength::of_fit_content()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_max_width_stretch(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_max_dimension(Dimension::Width, StyleSizeLength::of_stretch()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_max_width(&self) -> Value { self.borrow().style.max_dimension(Dimension::Width).to_value() }

    pub fn set_style_max_height(&self, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_max_dimension(Dimension::Height, StyleSizeLength::points(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_max_height_percent(&self, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_max_dimension(Dimension::Height, StyleSizeLength::percent(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_max_height_max_content(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_max_dimension(Dimension::Height, StyleSizeLength::of_max_content()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_max_height_fit_content(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_max_dimension(Dimension::Height, StyleSizeLength::of_fit_content()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_max_height_stretch(&self) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_max_dimension(Dimension::Height, StyleSizeLength::of_stretch()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_max_height(&self) -> Value { self.borrow().style.max_dimension(Dimension::Height).to_value() }

    // ---- edge-based properties ----
    pub fn set_style_margin(&self, edge: Edge, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_margin(edge, StyleLength::points(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_margin_percent(&self, edge: Edge, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_margin(edge, StyleLength::percent(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_margin_auto(&self, edge: Edge) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_margin(edge, StyleLength::of_auto()); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_margin(&self, edge: Edge) -> Value { self.borrow().style.margin(edge).to_value() }

    pub fn set_style_position(&self, edge: Edge, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_position(edge, StyleLength::points(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_position_percent(&self, edge: Edge, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_position(edge, StyleLength::percent(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_position_auto(&self, edge: Edge) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_position_auto(edge); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_position(&self, edge: Edge) -> Value { self.borrow().style.position(edge).to_value() }

    pub fn set_style_padding(&self, edge: Edge, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_padding(edge, StyleLength::points(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_padding_percent(&self, edge: Edge, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_padding(edge, StyleLength::percent(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_padding(&self, edge: Edge) -> Value { self.borrow().style.padding(edge).to_value() }

    pub fn set_style_border(&self, edge: Edge, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_border(edge, StyleLength::points(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_border(&self, edge: Edge) -> f32 {
        let v = self.borrow().style.border(edge);
        if v.is_defined() { v.value().unwrap_or_default(f32::NAN) } else { f32::NAN }
    }

    pub fn set_style_gap(&self, gutter: Gutter, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_gap(gutter, StyleLength::points(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn set_style_gap_percent(&self, gutter: Gutter, v: f32) { let _old = self.borrow().style.clone(); self.borrow_mut().style.set_gap(gutter, StyleLength::percent(v)); if _old != self.borrow().style { self.mark_dirty_and_propagate(); } }
    pub fn style_gap(&self, gutter: Gutter) -> Value { self.borrow().style.gap(gutter).to_value() }

    /// Mirrors `YGNodeCalculateLayout`.
    pub fn calculate_layout(&self, available_width: f32, available_height: f32, owner_direction: Direction) {
        crate::algorithm::calculate_layout(self, available_width, available_height, owner_direction);
    }

    pub fn copy_style_from(&self, src: &NodeRef) {
        self.borrow_mut().style = src.borrow().style.clone();
        self.mark_dirty_and_propagate();
    }
}


// A simple convenience constructor analogous to YGNodeNew()
pub fn new_node() -> NodeRef { NodeRef::new() }
pub fn new_node_with_config(cfg: crate::config::ConfigRef) -> NodeRef { NodeRef::with_config(cfg) }

pub fn new_node_type(t: NodeType) -> NodeRef {
    let n = NodeRef::new();
    n.set_node_type(t);
    n
}
