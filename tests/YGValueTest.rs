//! Ported from `tests/YGValueTest.cpp`.

use yoga::{Unit, Value, YG_UNDEFINED};

#[test]
fn supports_equality() {
    assert_eq!(
        Value { value: 12.5, unit: Unit::Percent },
        Value { value: 12.5, unit: Unit::Percent }
    );
    assert_ne!(
        Value { value: 12.5, unit: Unit::Percent },
        Value { value: 56.7, unit: Unit::Percent }
    );
    assert_ne!(
        Value { value: 12.5, unit: Unit::Percent },
        Value { value: 12.5, unit: Unit::Point }
    );
    assert_ne!(
        Value { value: 12.5, unit: Unit::Percent },
        Value { value: 12.5, unit: Unit::Auto }
    );
    assert_ne!(
        Value { value: 12.5, unit: Unit::Percent },
        Value { value: 12.5, unit: Unit::Undefined }
    );

    assert_eq!(
        Value { value: 12.5, unit: Unit::Undefined },
        Value { value: YG_UNDEFINED, unit: Unit::Undefined }
    );
    assert_eq!(
        Value { value: 0.0, unit: Unit::Auto },
        Value { value: -1.0, unit: Unit::Auto }
    );
}
