use gpui_kit::{Action, App, KeyBinding};

pub mod layer_shell;
#[cfg(target_os = "macos")]
mod macos_probe;
mod overlay_host;
pub mod probe;
pub mod registry;
mod shell;
mod shims;
pub mod spawn;
pub mod spec;

pub use layer_shell::{FloatSurface, LayerShellSpec, WidgetLayer, spawn_floating_after_displays};
pub use overlay_host::OverlayFloatHost;
pub use probe::{FloatingPlatformInfo, NotchGeometry, probe};
pub(crate) use registry::ViewFactory;
pub use registry::{
    FloatingHandle, FloatingWindowEntry, FloatingWindowRegistry, floating_snapshot, is_open,
};
pub use spawn::{
    close_all_floating, close_floating, respawn_floating, set_floating_always_on_top,
    set_floating_click_through, spawn_floating, spawn_screen_floating,
};
pub use spec::{FloatAnchor, FloatLevel, FloatingSpec, FloatingWindowId, Placement9};

#[derive(Action, Clone, PartialEq, Eq, serde::Deserialize)]
#[action(namespace = floating, no_json)]
pub struct DismissFloating;

pub fn init(cx: &mut App) {
    registry::install_close_tracker(cx);
    cx.bind_keys([KeyBinding::new("escape", DismissFloating, Some("floating"))]);
    probe::register_capabilities(cx);
    probe::init(cx);
    layer_shell::init(cx);
}
