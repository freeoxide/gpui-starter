pub mod controller;
pub mod geometry;
pub mod view;
pub mod widgets;

#[cfg(target_os = "macos")]
pub(crate) mod macos;

pub use controller::{init, is_open, toggle};

pub(crate) const LOG: &str = "gpui_starter::features::notch";
