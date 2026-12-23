pub mod apply;
pub mod brand;
pub mod cli;
pub mod error;
pub mod icon;
pub mod identity;
pub mod manifest;
pub mod paths;
pub mod plan;
pub mod render;
pub mod resolve;
pub mod source;
pub mod state;

#[cfg(desktop_window)]
pub mod desktop;
#[cfg(desktop_window)]
pub mod native_controls;
#[cfg(feature = "tui")]
pub mod tui;

#[cfg(desktop_window)]
#[nsh_core::prelude::native_module("gpui-starter/native")]
fn native(registry: &mut nsh_core::element::Registry) {
    registry
        .register::<native_controls::NativeButton>()
        .register::<native_controls::NativeCheckbox>()
        .register::<native_controls::NativeSegmented>()
        .register::<native_controls::NativeTextField>()
        .module::<desktop::Generator>();
}
