//! Mirrors `yoga/event/event.{h,cpp}`.
//!
//! Provides a thread-local event hub that lets tests subscribe to layout
//! events emitted by the algorithm. The Rust port emits the same events
//! upstream emits, with the following adaptations matching the TypeScript
//! reference port:
//!
//! - `NodeAllocation` fires on `NodeRef::new` / `NodeRef::with_config` /
//!   `NodeRef::clone_node`.
//! - `NodeDeallocation` is not emitted because nodes are reference-counted
//!   (`Rc<RefCell<…>>`), matching how the TypeScript port handles GC.

use std::cell::RefCell;
use std::rc::Rc;

use crate::config::ConfigRef;
use crate::enums::MeasureMode;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum LayoutType {
    Layout = 0,
    Measure = 1,
    CachedLayout = 2,
    CachedMeasure = 3,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum LayoutPassReason {
    Initial = 0,
    AbsLayout = 1,
    Stretch = 2,
    MultilineStretch = 3,
    FlexLayout = 4,
    MeasureChild = 5,
    AbsMeasureChild = 6,
    FlexMeasure = 7,
    GridLayout = 8,
}

pub const LAYOUT_PASS_REASON_COUNT: usize = 9;

#[derive(Debug, Default, Copy, Clone)]
pub struct LayoutData {
    pub layouts: i32,
    pub measures: i32,
    pub max_measure_cache: u32,
    pub cached_layouts: i32,
    pub cached_measures: i32,
    pub measure_callbacks: i32,
    pub measure_callback_reasons_count: [i32; LAYOUT_PASS_REASON_COUNT],
}

pub fn layout_pass_reason_to_string(value: LayoutPassReason) -> &'static str {
    match value {
        LayoutPassReason::Initial => "initial",
        LayoutPassReason::AbsLayout => "abs_layout",
        LayoutPassReason::Stretch => "stretch",
        LayoutPassReason::MultilineStretch => "multiline_stretch",
        LayoutPassReason::FlexLayout => "flex_layout",
        LayoutPassReason::MeasureChild => "measure_child",
        LayoutPassReason::AbsMeasureChild => "abs_measure_child",
        LayoutPassReason::FlexMeasure => "flex_measure",
        LayoutPassReason::GridLayout => "grid_layout",
    }
}

/// Identifier of an event payload. Mirrors `Event::Type` in upstream.
#[derive(Debug, Clone)]
pub enum EventData {
    NodeAllocation { config: ConfigRef },
    NodeDeallocation { config: ConfigRef },
    LayoutPassStart,
    LayoutPassEnd { layout_data: LayoutData },
    NodeLayout { layout_type: LayoutType },
    MeasureCallbackStart,
    MeasureCallbackEnd {
        width: f32,
        width_measure_mode: MeasureMode,
        height: f32,
        height_measure_mode: MeasureMode,
        measured_width: f32,
        measured_height: f32,
        reason: LayoutPassReason,
    },
    NodeBaselineStart,
    NodeBaselineEnd,
}

impl EventData {
    pub fn type_tag(&self) -> EventType {
        match self {
            EventData::NodeAllocation { .. } => EventType::NodeAllocation,
            EventData::NodeDeallocation { .. } => EventType::NodeDeallocation,
            EventData::LayoutPassStart => EventType::LayoutPassStart,
            EventData::LayoutPassEnd { .. } => EventType::LayoutPassEnd,
            EventData::NodeLayout { .. } => EventType::NodeLayout,
            EventData::MeasureCallbackStart => EventType::MeasureCallbackStart,
            EventData::MeasureCallbackEnd { .. } => EventType::MeasureCallbackEnd,
            EventData::NodeBaselineStart => EventType::NodeBaselineStart,
            EventData::NodeBaselineEnd => EventType::NodeBaselineEnd,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum EventType {
    NodeAllocation,
    NodeDeallocation,
    LayoutPassStart,
    LayoutPassEnd,
    NodeLayout,
    MeasureCallbackStart,
    MeasureCallbackEnd,
    NodeBaselineStart,
    NodeBaselineEnd,
}

pub type Subscriber = Rc<dyn Fn(&crate::node::NodeRef, &EventData)>;

thread_local! {
    static SUBSCRIBERS: RefCell<Vec<Subscriber>> = const { RefCell::new(Vec::new()) };
}

/// Subscribes a callback for all subsequent events on this thread. Returns a
/// drop-guard which unsubscribes on `Drop`, mirroring upstream
/// `ScopedEventSubscription`.
pub struct Subscription {
    handle: Subscriber,
}

impl Drop for Subscription {
    fn drop(&mut self) {
        SUBSCRIBERS.with(|s| {
            let mut subs = s.borrow_mut();
            if let Some(pos) = subs.iter().position(|f| Rc::ptr_eq(f, &self.handle)) {
                subs.remove(pos);
            }
        });
    }
}

pub fn subscribe<F: Fn(&crate::node::NodeRef, &EventData) + 'static>(f: F) -> Subscription {
    let handle: Subscriber = Rc::new(f);
    SUBSCRIBERS.with(|s| s.borrow_mut().push(handle.clone()));
    Subscription { handle }
}

/// Publish an event. Called by the layout engine and `Node` constructors.
pub fn publish(node: &crate::node::NodeRef, data: EventData) {
    let subs: Vec<Subscriber> = SUBSCRIBERS.with(|s| s.borrow().clone());
    for sub in subs {
        sub(node, &data);
    }
}

/// Reset all subscriptions. Used between tests for isolation.
pub fn reset() {
    SUBSCRIBERS.with(|s| s.borrow_mut().clear());
}
