//! Extra Node helpers used by the layout algorithm. Mirrors the various
//! `node.setLayoutFoo()` / `node.getFoo()` accessors from the TS port.

use crate::enums::{Dimension, Display, Errata, FlexDirection, PhysicalEdge};
use crate::node::cached_measurement::CachedMeasurement;
use crate::node::layout_results::LayoutResults;
use crate::node::NodeRef;
use crate::numeric::FloatOptional;

impl NodeRef {
    pub fn set_layout_position(&self, value: f32, edge: PhysicalEdge) {
        self.borrow_mut().layout.set_position(edge, value);
    }
    pub fn set_layout_dimension(&self, value: f32, axis: Dimension) {
        self.borrow_mut().layout.set_dimension(axis, value);
        self.borrow_mut().layout.set_raw_dimension(axis, value);
    }
    pub fn set_layout_measured_dimension(&self, value: f32, axis: Dimension) {
        self.borrow_mut().layout.set_measured_dimension(axis, value);
    }
    pub fn set_layout_margin(&self, value: f32, edge: PhysicalEdge) {
        self.borrow_mut().layout.set_margin(edge, value);
    }
    pub fn set_layout_border(&self, value: f32, edge: PhysicalEdge) {
        self.borrow_mut().layout.set_border(edge, value);
    }
    pub fn set_layout_padding(&self, value: f32, edge: PhysicalEdge) {
        self.borrow_mut().layout.set_padding(edge, value);
    }
    pub fn set_layout_had_overflow(&self, v: bool) {
        self.borrow_mut().layout.set_had_overflow(v);
    }
    pub fn set_layout_direction(&self, v: crate::enums::Direction) {
        self.borrow_mut().layout.set_direction(v);
    }
    pub fn set_layout_computed_flex_basis(&self, v: FloatOptional) {
        self.borrow_mut().layout.computed_flex_basis = v;
    }
    pub fn set_layout_unclamped_flex_basis(&self, v: FloatOptional) {
        self.borrow_mut().layout.unclamped_flex_basis = v;
    }
    pub fn unclamped_flex_basis(&self) -> FloatOptional {
        self.borrow().layout.unclamped_flex_basis
    }
    pub fn set_layout_computed_flex_basis_generation(&self, v: u32) {
        self.borrow_mut().layout.computed_flex_basis_generation = v;
    }

    pub fn reset_layout(&self) {
        self.borrow_mut().layout = LayoutResults::default();
    }

    pub fn has_contents_children(&self) -> bool {
        self.borrow().contents_children_count > 0
    }

    pub fn clone_contents_children_if_needed(&self) {
        // Same semantics as clone_children_if_needed but only for
        // display:contents children (and their descendants). We use the
        // generic clone_children_if_needed which is fine here.
        self.clone_children_if_needed();
    }

    /// Returns a flattened list of children, expanding any child with
    /// `display: contents` by inserting its own children in place. Mirrors
    /// `LayoutableChildren::toArray()` in TS.
    pub fn get_layout_children(&self) -> Vec<NodeRef> {
        let mut out = Vec::new();
        for c in self.children() {
            if c.borrow().style.display() == Display::Contents {
                let sub = c.get_layout_children();
                out.extend(sub);
            } else {
                out.push(c);
            }
        }
        out
    }

    pub fn get_layout_child_count(&self) -> usize {
        let mut count = 0;
        for c in self.children() {
            if c.borrow().style.display() == Display::Contents {
                count += c.get_layout_child_count();
            } else {
                count += 1;
            }
        }
        count
    }

    pub fn has_errata(&self, errata: Errata) -> bool {
        self.borrow().config.borrow().has_errata(errata)
    }

    pub fn get_layout(&self) -> std::cell::Ref<'_, LayoutResults> {
        std::cell::Ref::map(self.borrow(), |d| &d.layout)
    }

    pub fn get_owner(&self) -> Option<NodeRef> {
        self.owner()
    }

    pub fn get_config_version(&self) -> u32 {
        self.borrow().config.borrow().version()
    }

    /// Helper: set padding+border on layout from current style — mirrors the
    /// padding/border setup in `calculateLayoutImpl`.
    pub fn dimension_with_margin_axis(&self, axis: FlexDirection, width_size: f32) -> f32 {
        let me = self.borrow();
        me.layout.measured_dimension(axis.dimension())
            + me.style.compute_margin_for_axis(axis, width_size)
    }

    pub fn cached_layout_mut(&self) -> std::cell::RefMut<'_, CachedMeasurement> {
        std::cell::RefMut::map(self.borrow_mut(), |d| &mut d.layout.cached_layout)
    }
}
