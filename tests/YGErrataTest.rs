//! Ported from `yoga-ts/tests/YGErrataTest.test.ts` (JS-only suite).

mod common;

use yoga::Errata;

#[test]
fn errata_all_contains_example_errata() {
    let config = yoga::config::new_config();
    config.borrow_mut().set_errata(Errata::ALL);
    assert_eq!(Errata::ALL, config.borrow().errata());
    assert!(config.borrow().has_errata(Errata::STRETCH_FLEX_BASIS));
}

#[test]
fn errata_none_omits_example_errata() {
    let config = yoga::config::new_config();
    config.borrow_mut().set_errata(Errata::NONE);
    assert_eq!(Errata::NONE, config.borrow().errata());
    assert!(!config.borrow().has_errata(Errata::STRETCH_FLEX_BASIS));
}

#[test]
fn errata_is_settable() {
    let config = yoga::config::new_config();
    config.borrow_mut().set_errata(Errata::ALL);
    assert_eq!(Errata::ALL, config.borrow().errata());

    config.borrow_mut().set_errata(Errata::NONE);
    assert_eq!(Errata::NONE, config.borrow().errata());
}
