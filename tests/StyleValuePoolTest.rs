//! Ported from `tests/StyleValuePoolTest.cpp` (upstream).

mod common;

use yoga::style::{StyleLength, StyleSizeLength, StyleValueHandle, StyleValuePool};
use yoga::FloatOptional;

#[test]
fn undefined_at_init() {
    let pool = StyleValuePool::new();
    let handle = StyleValueHandle::default();
    assert!(handle.is_undefined());
    assert!(!handle.is_defined());
    assert_eq!(pool.get_length(handle), StyleLength::undefined());
    assert_eq!(pool.get_number(handle), FloatOptional::undefined());
}

#[test]
fn auto_at_init() {
    let pool = StyleValuePool::new();
    let handle = StyleValueHandle::of_auto();
    assert!(handle.is_auto());
    assert_eq!(pool.get_length(handle), StyleLength::of_auto());
}

#[test]
fn store_small_int_points() {
    let mut pool = StyleValuePool::new();
    let mut handle = StyleValueHandle::default();
    pool.store_length(&mut handle, StyleLength::points(10.0));
    assert_eq!(pool.get_length(handle), StyleLength::points(10.0));
}

#[test]
fn store_small_negative_int_points() {
    let mut pool = StyleValuePool::new();
    let mut handle = StyleValueHandle::default();
    pool.store_length(&mut handle, StyleLength::points(-10.0));
    assert_eq!(pool.get_length(handle), StyleLength::points(-10.0));
}

#[test]
fn store_small_int_percent() {
    let mut pool = StyleValuePool::new();
    let mut handle = StyleValueHandle::default();
    pool.store_length(&mut handle, StyleLength::percent(10.0));
    assert_eq!(pool.get_length(handle), StyleLength::percent(10.0));
}

#[test]
fn store_large_int_percent() {
    let mut pool = StyleValuePool::new();
    let mut handle = StyleValueHandle::default();
    pool.store_length(&mut handle, StyleLength::percent(262144.0));
    assert_eq!(pool.get_length(handle), StyleLength::percent(262144.0));
}

#[test]
fn store_large_int_after_small_int() {
    let mut pool = StyleValuePool::new();
    let mut handle = StyleValueHandle::default();
    pool.store_length(&mut handle, StyleLength::percent(10.0));
    pool.store_length(&mut handle, StyleLength::percent(262144.0));
    assert_eq!(pool.get_length(handle), StyleLength::percent(262144.0));
}

#[test]
fn store_small_int_after_large_int() {
    let mut pool = StyleValuePool::new();
    let mut handle = StyleValueHandle::default();
    pool.store_length(&mut handle, StyleLength::percent(262144.0));
    pool.store_length(&mut handle, StyleLength::percent(10.0));
    assert_eq!(pool.get_length(handle), StyleLength::percent(10.0));
}

#[test]
fn store_small_int_number() {
    let mut pool = StyleValuePool::new();
    let mut handle = StyleValueHandle::default();
    pool.store_number(&mut handle, FloatOptional::new(10.0));
    assert_eq!(pool.get_number(handle), FloatOptional::new(10.0));
}

#[test]
fn store_undefined() {
    let mut pool = StyleValuePool::new();
    let mut handle = StyleValueHandle::default();
    pool.store_length(&mut handle, StyleLength::undefined());
    assert!(handle.is_undefined());
    assert!(!handle.is_defined());
    assert_eq!(pool.get_length(handle), StyleLength::undefined());
}

#[test]
fn store_undefined_after_small_int() {
    let mut pool = StyleValuePool::new();
    let mut handle = StyleValueHandle::default();
    pool.store_length(&mut handle, StyleLength::points(10.0));
    pool.store_length(&mut handle, StyleLength::undefined());
    assert!(handle.is_undefined());
    assert!(!handle.is_defined());
    assert_eq!(pool.get_length(handle), StyleLength::undefined());
}

#[test]
fn store_undefined_after_large_int() {
    let mut pool = StyleValuePool::new();
    let mut handle = StyleValueHandle::default();
    pool.store_length(&mut handle, StyleLength::points(262144.0));
    pool.store_length(&mut handle, StyleLength::undefined());
    assert!(handle.is_undefined());
    assert!(!handle.is_defined());
    assert_eq!(pool.get_length(handle), StyleLength::undefined());
}

#[test]
fn store_keywords() {
    let mut pool = StyleValuePool::new();
    let mut handle_max_content = StyleValueHandle::default();
    let mut handle_fit_content = StyleValueHandle::default();
    let mut handle_stretch = StyleValueHandle::default();
    pool.store_size(&mut handle_max_content, StyleSizeLength::of_max_content());
    pool.store_size(&mut handle_fit_content, StyleSizeLength::of_fit_content());
    pool.store_size(&mut handle_stretch, StyleSizeLength::of_stretch());
    assert_eq!(pool.get_size(handle_max_content), StyleSizeLength::of_max_content());
    assert_eq!(pool.get_size(handle_fit_content), StyleSizeLength::of_fit_content());
    assert_eq!(pool.get_size(handle_stretch), StyleSizeLength::of_stretch());
}
