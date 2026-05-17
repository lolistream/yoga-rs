//! Ported from `tests/YGConfigTest.cpp` (upstream).

#[macro_use]
mod common;

use std::cell::Cell;
use std::rc::Rc;
use yoga::{config::config_update_invalidates_layout, Direction, Errata, ExperimentalFeature, NodeRef, YG_UNDEFINED};

#[test]
fn uses_values_provided_by_cloning_callback() {
    // Mirrors upstream `ConfigCloningTest::uses_values_provided_by_cloning_callback`.
    let config = yoga::config::new_config();
    let cloned_target = NodeRef::with_config(config.clone());
    let ct = cloned_target.clone();
    config.borrow_mut().set_clone_node_callback(move |_old, _owner, _i| Some(ct.clone()));

    let node = NodeRef::with_config(config.clone());
    let owner = NodeRef::with_config(config.clone());
    let clone = config.borrow().clone_node(&node, &owner, 0);
    assert_eq!(clone, cloned_target);
}

#[test]
fn falls_back_to_regular_cloning_if_callback_returns_null() {
    // Mirrors upstream `ConfigCloningTest::falls_back_to_regular_cloning_if_callback_returns_null`.
    let config = yoga::config::new_config();
    config.borrow_mut().set_clone_node_callback(|_, _, _| None);

    let node = NodeRef::with_config(config.clone());
    let owner = NodeRef::with_config(config.clone());
    let clone = config.borrow().clone_node(&node, &owner, 0);
    assert_ne!(clone, node, "fallback clone should have produced a fresh node");
}

#[test]
#[should_panic(expected = "value must be >= 0")]
fn config_point_scale_factor_negative_throws() {
    // Mirrors `tests/YGConfigTest.cpp::config_point_scale_factor_negative_throws`.
    let config = yoga::config::new_config();
    config.borrow_mut().set_point_scale_factor(0.0);
    assert_eq!(0.0, config.borrow().point_scale_factor());
    // Negative point scale factor panics.
    config.borrow_mut().set_point_scale_factor(-1.0);
}

#[test]
fn config_point_scale_factor_negative_preserves_value() {
    // Companion assertion from upstream: value is unchanged after the panic.
    let config = yoga::config::new_config();
    config.borrow_mut().set_point_scale_factor(0.0);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        config.borrow_mut().set_point_scale_factor(-1.0);
    }));
    assert!(result.is_err(), "expected panic on negative scale");
    assert_eq!(0.0, config.borrow().point_scale_factor());
}

#[test]
fn config_set_logger_null_resets_to_default_logger() {
    // Mirrors `tests/YGConfigTest.cpp::config_set_logger_null_resets_to_default_logger`.
    let config = yoga::config::new_config();
    let custom_called: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let cc = custom_called.clone();
    config.borrow_mut().set_logger(move |_cfg, _level, _msg| cc.set(true));

    let node = NodeRef::with_config(config.clone());
    node.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);

    // Trigger a log by setting a negative point scale factor (which logs
    // before panicking — see `Config::set_point_scale_factor`).
    custom_called.set(false);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        config.borrow_mut().set_point_scale_factor(-1.0);
    }));
    assert!(result.is_err());
    assert!(custom_called.get(), "custom logger was not invoked");

    // Reset logger to null — custom logger should not fire on subsequent
    // panic-triggering negative set.
    config.borrow_mut().clear_logger();
    custom_called.set(false);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        config.borrow_mut().set_point_scale_factor(-2.0);
    }));
    assert!(result.is_err());
    assert!(!custom_called.get());
}

#[test]
fn config_version_increments_only_on_actual_changes() {
    let config = yoga::config::new_config();

    let initial_version = config.borrow().version();

    config.borrow_mut().set_point_scale_factor(2.0);
    assert_eq!(config.borrow().version(), initial_version + 1);

    config.borrow_mut().set_point_scale_factor(2.0);
    assert_eq!(config.borrow().version(), initial_version + 1);

    config.borrow_mut().set_errata(Errata::STRETCH_FLEX_BASIS);
    assert_eq!(config.borrow().version(), initial_version + 2);

    config.borrow_mut().set_errata(Errata::STRETCH_FLEX_BASIS);
    assert_eq!(config.borrow().version(), initial_version + 2);

    config
        .borrow_mut()
        .set_experimental_feature_enabled(ExperimentalFeature::WebFlexBasis, true);
    assert_eq!(config.borrow().version(), initial_version + 3);

    config
        .borrow_mut()
        .set_experimental_feature_enabled(ExperimentalFeature::WebFlexBasis, true);
    assert_eq!(config.borrow().version(), initial_version + 3);
}

#[test]
fn config_update_invalidates_layout_detects_each_property() {
    let config1 = yoga::config::new_config();
    let config2 = yoga::config::new_config();

    assert!(!config_update_invalidates_layout(
        &config1.borrow(),
        &config2.borrow()
    ));

    config2.borrow_mut().set_errata(Errata::STRETCH_FLEX_BASIS);
    assert!(config_update_invalidates_layout(
        &config1.borrow(),
        &config2.borrow()
    ));

    config1.borrow_mut().set_errata(Errata::STRETCH_FLEX_BASIS);
    assert!(!config_update_invalidates_layout(
        &config1.borrow(),
        &config2.borrow()
    ));

    config2.borrow_mut().set_point_scale_factor(3.0);
    assert!(config_update_invalidates_layout(
        &config1.borrow(),
        &config2.borrow()
    ));

    config1.borrow_mut().set_point_scale_factor(3.0);
    assert!(!config_update_invalidates_layout(
        &config1.borrow(),
        &config2.borrow()
    ));

    config2.borrow_mut().set_use_web_defaults(true);
    assert!(config_update_invalidates_layout(
        &config1.borrow(),
        &config2.borrow()
    ));

    config1.borrow_mut().set_use_web_defaults(true);
    assert!(!config_update_invalidates_layout(
        &config1.borrow(),
        &config2.borrow()
    ));

    config2
        .borrow_mut()
        .set_experimental_feature_enabled(ExperimentalFeature::WebFlexBasis, true);
    assert!(config_update_invalidates_layout(
        &config1.borrow(),
        &config2.borrow()
    ));
}

#[test]
fn config_errata_bitmask_add_remove_operations() {
    let config = yoga::config::new_config();

    assert!(!config.borrow().has_errata(Errata::STRETCH_FLEX_BASIS));
    assert!(!config
        .borrow()
        .has_errata(Errata::ABSOLUTE_POSITION_WITHOUT_INSETS_EXCLUDES_PADDING));

    config.borrow_mut().add_errata(Errata::STRETCH_FLEX_BASIS);
    assert!(config.borrow().has_errata(Errata::STRETCH_FLEX_BASIS));
    assert!(!config
        .borrow()
        .has_errata(Errata::ABSOLUTE_POSITION_WITHOUT_INSETS_EXCLUDES_PADDING));

    config
        .borrow_mut()
        .add_errata(Errata::ABSOLUTE_POSITION_WITHOUT_INSETS_EXCLUDES_PADDING);
    assert!(config.borrow().has_errata(Errata::STRETCH_FLEX_BASIS));
    assert!(config
        .borrow()
        .has_errata(Errata::ABSOLUTE_POSITION_WITHOUT_INSETS_EXCLUDES_PADDING));

    config
        .borrow_mut()
        .remove_errata(Errata::STRETCH_FLEX_BASIS);
    assert!(!config.borrow().has_errata(Errata::STRETCH_FLEX_BASIS));
    assert!(config
        .borrow()
        .has_errata(Errata::ABSOLUTE_POSITION_WITHOUT_INSETS_EXCLUDES_PADDING));

    config
        .borrow_mut()
        .remove_errata(Errata::ABSOLUTE_POSITION_WITHOUT_INSETS_EXCLUDES_PADDING);
    assert_eq!(config.borrow().errata(), Errata::NONE);
}
