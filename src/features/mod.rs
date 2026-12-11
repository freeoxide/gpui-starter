pub mod command_palette;
#[cfg(feature = "menubar-charts")]
pub mod menubar_charts;
#[cfg(feature = "notch")]
pub mod notch;
pub mod pages;
mod palette;
pub mod tutorial;
#[cfg(feature = "wgpu")]
pub mod wgpu;
