//! `yoga` — pure-Rust reimplementation of Facebook's Yoga flexbox layout engine.
//!
//! See `PORT_PLAN.md` at the crate root for the porting strategy.

#![allow(clippy::module_name_repetitions)]
#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

pub mod algorithm;
pub mod config;
pub mod debug;
pub mod enums;
pub mod event;
pub mod node;
pub mod numeric;
pub mod style;
pub mod value;
pub mod api;

pub use algorithm::calculate_layout;
pub use config::{Config, ConfigRef};
pub use enums::*;
pub use node::{LayoutResults, NodeRef, Size};
pub use numeric::FloatOptional;
pub use style::{Style, StyleLength, StyleSizeLength};
pub use value::{float_is_undefined, Value, YG_UNDEFINED};
