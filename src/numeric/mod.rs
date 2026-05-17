//! Mirrors `yoga/numeric/FloatOptional.h` and `yoga/numeric/Comparison.h`.

pub mod comparison;
pub mod float_optional;

pub use comparison::{is_defined, is_inf, is_undefined, min_or_defined};
pub use float_optional::FloatOptional;

// Disambiguated re-exports: function names collide between comparison/ float_optional.
pub use comparison::inexact_equals;
pub use comparison::max_or_defined;
// The FloatOptional flavor is available via the float_optional module path.
pub use float_optional::inexact_equals as inexact_equals_fo;
pub use float_optional::max_or_defined as max_or_defined_fo;
