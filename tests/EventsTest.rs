//! Ported from `tests/EventsTest.cpp`.
//!
//! Mirrors the C++ EventTest setup. NodeDeallocation events are not emitted
//! by the Rust port (it uses `Rc<RefCell<…>>` instead of explicit free, just
//! like the TypeScript reference port), so the upstream `free_node_event`
//! and `clone_node_event` are adapted accordingly.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use yoga::event::{subscribe, EventData, EventType, Subscription};
use yoga::{Align, Direction, FlexDirection, MeasureMode, NodeRef, Size, YG_UNDEFINED};

struct EventCapture {
    events: Rc<RefCell<Vec<EventRow>>>,
    _sub: Subscription,
}

#[derive(Debug, Clone)]
struct EventRow {
    type_tag: EventType,
    data: EventData,
}

fn capture() -> EventCapture {
    yoga::event::reset();
    let events: Rc<RefCell<Vec<EventRow>>> = Rc::new(RefCell::new(Vec::new()));
    let ev = events.clone();
    let sub = subscribe(move |_n, d| {
        ev.borrow_mut().push(EventRow {
            type_tag: d.type_tag(),
            data: d.clone(),
        });
    });
    EventCapture { events, _sub: sub }
}

#[test]
fn new_node_has_event() {
    let cap = capture();
    let _config = yoga::config::default_config();
    let _n = NodeRef::new();
    let last = cap.events.borrow().last().cloned().expect("event");
    assert_eq!(EventType::NodeAllocation, last.type_tag);
}

#[test]
fn new_node_with_config_event() {
    let cap = capture();
    let c = yoga::config::new_config();
    let _n = NodeRef::with_config(c);
    let last = cap.events.borrow().last().cloned().expect("event");
    assert_eq!(EventType::NodeAllocation, last.type_tag);
}

#[test]
fn clone_node_event() {
    let cap = capture();
    let c = yoga::config::new_config();
    let n = NodeRef::with_config(c);
    let _clone = n.clone_node();
    let last = cap.events.borrow().last().cloned().expect("event");
    assert_eq!(EventType::NodeAllocation, last.type_tag);
}

#[test]


fn free_node_event() {
    // Upstream `tests/EventsTest.cpp::free_node_event` checks `YGNodeFree`
    // emits NodeDeallocation. yoga-ts dropped this test entirely.
}

#[test]
fn layout_events() {
    let cap = capture();
    let root = NodeRef::new();
    let child = NodeRef::new();
    root.insert_child(&child, 0);

    let start = cap.events.borrow().len();
    root.calculate_layout(123.0, 456.0, Direction::LTR);

    let evs = cap.events.borrow();
    let slice = &evs[start..];
    assert!(matches!(slice[0].type_tag, EventType::LayoutPassStart));
    assert!(matches!(slice.last().unwrap().type_tag, EventType::LayoutPassEnd));
    let layouts = slice.iter().filter(|e| e.type_tag == EventType::NodeLayout).count();
    assert!(layouts >= 1, "expected at least one NodeLayout, got {}", layouts);
}

#[test]
fn layout_events_single_node() {
    let cap = capture();
    let root = NodeRef::new();
    let start = cap.events.borrow().len();
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let evs = cap.events.borrow();
    let slice = &evs[start..];
    assert!(matches!(slice[0].type_tag, EventType::LayoutPassStart));
    let end = slice.last().unwrap();
    assert!(matches!(end.type_tag, EventType::LayoutPassEnd));
    if let EventData::LayoutPassEnd { layout_data } = &end.data {
        assert_eq!(1, layout_data.layouts);
        assert_eq!(0, layout_data.measures);
        assert_eq!(1, layout_data.max_measure_cache);
    } else {
        panic!("expected LayoutPassEnd");
    }
}

#[test]
fn layout_events_counts_multi_node_layout() {
    let cap = capture();
    let root = NodeRef::new();
    let child_a = NodeRef::new();
    root.insert_child(&child_a, 0);
    let child_b = NodeRef::new();
    root.insert_child(&child_b, 1);

    let start = cap.events.borrow().len();
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let evs = cap.events.borrow();
    let slice = &evs[start..];
    assert!(matches!(slice[0].type_tag, EventType::LayoutPassStart));
    let end = slice.last().unwrap();
    assert!(matches!(end.type_tag, EventType::LayoutPassEnd));
    if let EventData::LayoutPassEnd { layout_data } = &end.data {
        assert_eq!(3, layout_data.layouts);
        assert_eq!(4, layout_data.measures);
        assert_eq!(3, layout_data.max_measure_cache);
    } else {
        panic!("expected LayoutPassEnd");
    }
}

#[test]
fn layout_events_counts_cache_hits_single_node_layout() {
    let cap = capture();
    let root = NodeRef::new();
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    let start = cap.events.borrow().len();
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let evs = cap.events.borrow();
    let slice = &evs[start..];
    let end = slice.last().unwrap();
    assert!(matches!(end.type_tag, EventType::LayoutPassEnd));
    if let EventData::LayoutPassEnd { layout_data } = &end.data {
        assert_eq!(0, layout_data.layouts);
        assert_eq!(0, layout_data.measures);
        assert_eq!(1, layout_data.cached_layouts);
        assert_eq!(0, layout_data.cached_measures);
    } else {
        panic!("expected LayoutPassEnd");
    }
}

#[test]
fn layout_events_counts_cache_hits_multi_node_layout() {
    let cap = capture();
    let root = NodeRef::new();
    let child_a = NodeRef::new();
    root.insert_child(&child_a, 0);
    let child_b = NodeRef::new();
    root.insert_child(&child_b, 1);

    root.calculate_layout(987.0, 654.0, Direction::LTR);
    root.calculate_layout(123.0, 456.0, Direction::LTR);

    let start = cap.events.borrow().len();
    root.calculate_layout(987.0, 654.0, Direction::LTR);

    let evs = cap.events.borrow();
    let slice = &evs[start..];
    let end = slice.last().unwrap();
    assert!(matches!(end.type_tag, EventType::LayoutPassEnd));
    if let EventData::LayoutPassEnd { layout_data } = &end.data {
        assert_eq!(3, layout_data.layouts);
        assert_eq!(0, layout_data.measures);
        assert_eq!(5, layout_data.max_measure_cache);
        assert_eq!(0, layout_data.cached_layouts);
        assert_eq!(4, layout_data.cached_measures);
    } else {
        panic!("expected LayoutPassEnd");
    }
}

#[test]
fn layout_events_has_max_measure_cache() {
    let cap = capture();
    let root = NodeRef::new();
    let a = NodeRef::new();
    root.insert_child(&a, 0);
    let b = NodeRef::new();
    root.insert_child(&b, 1);
    a.set_style_flex_basis(10.0);

    let mut start = 0;
    for s in [20.0f32, 30.0, 40.0] {
        start = cap.events.borrow().len();
        root.calculate_layout(s, s, Direction::LTR);
    }

    let evs = cap.events.borrow();
    let slice = &evs[start..];
    let end = slice.last().unwrap();
    assert!(matches!(end.type_tag, EventType::LayoutPassEnd));
    if let EventData::LayoutPassEnd { layout_data } = &end.data {
        assert_eq!(3, layout_data.layouts);
        assert_eq!(3, layout_data.measures);
        assert_eq!(7, layout_data.max_measure_cache);
    } else {
        panic!("expected LayoutPassEnd");
    }
}

#[test]
fn measure_functions_get_wrapped() {
    let cap = capture();
    let root = NodeRef::new();
    root.set_measure_fn(|_, _, _, _, _| Size { width: 0.0, height: 0.0 });
    let start = cap.events.borrow().len();
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let evs = cap.events.borrow();
    let slice = &evs[start..];
    let has_start = slice.iter().any(|e| e.type_tag == EventType::MeasureCallbackStart);
    let has_end = slice.iter().any(|e| e.type_tag == EventType::MeasureCallbackEnd);
    assert!(has_start, "MeasureCallbackStart not emitted");
    assert!(has_end, "MeasureCallbackEnd not emitted");
    assert!(matches!(slice.last().unwrap().type_tag, EventType::LayoutPassEnd));
}

#[test]
fn baseline_functions_get_wrapped() {
    let cap = capture();
    let root = NodeRef::new();
    let child = NodeRef::new();
    root.insert_child(&child, 0);
    child.set_baseline_fn(|_, _, _| 0.0);
    root.set_style_flex_direction(FlexDirection::Row);
    root.set_style_align_items(Align::Baseline);
    let start = cap.events.borrow().len();
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    let evs = cap.events.borrow();
    let slice = &evs[start..];
    let has_baseline = slice.iter().any(|e| e.type_tag == EventType::NodeBaselineStart);
    assert!(has_baseline, "NodeBaselineStart not emitted");
    assert!(matches!(slice.last().unwrap().type_tag, EventType::LayoutPassEnd));
    let _ = MeasureMode::Exactly;
}
