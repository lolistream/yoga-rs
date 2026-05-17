//! Mirrors `yoga/debug/Log.h` and `yoga/debug/AssertFatal.h`.

use crate::enums::LogLevel;

#[inline]
pub fn fatal_with_message(message: &str) -> ! {
    panic!("yoga: {}", message);
}

#[inline]
pub fn assert_fatal(condition: bool, message: &str) {
    if !condition {
        fatal_with_message(message);
    }
}

#[inline]
pub fn log(_level: LogLevel, _msg: &str) {
    // No-op default logger. Tests don't depend on log output.
}
