pub(crate) mod metrics;
mod panel;
mod sheet;

#[cfg(not(target_family = "wasm"))]
pub(crate) mod popover;

pub use sheet::open_sheet;

#[cfg(not(target_family = "wasm"))]
pub use popover::toggle_popover;

use gpui_kit::App;

use crate::capabilities::Capability;

pub(crate) const LOG: &str = "gpui_starter::menubar_charts";

pub fn init(cx: &mut App) {
    #[cfg(not(target_family = "wasm"))]
    crate::capabilities::set(
        Capability::MENUBAR_CHARTS,
        crate::capabilities::CapabilityStatus::supported_enabled(),
        cx,
    );
    #[cfg(target_family = "wasm")]
    crate::capabilities::set(
        Capability::MENUBAR_CHARTS,
        crate::capabilities::CapabilityStatus {
            supported: false,
            enabled: false,
            degraded: false,
            reason: Some("no menu bar or tray on wasm".into()),
            last_error: None,
        },
        cx,
    );
    #[cfg(target_os = "macos")]
    crate::capabilities::set(
        Capability::MENUBAR_CHARTS_ANCHORED,
        crate::capabilities::CapabilityStatus::supported_enabled(),
        cx,
    );
    #[cfg(not(target_os = "macos"))]
    crate::capabilities::set(
        Capability::MENUBAR_CHARTS_ANCHORED,
        crate::capabilities::CapabilityStatus {
            supported: false,
            enabled: false,
            degraded: false,
            reason: Some("menu-bar popover is macOS only; sheet fallback".into()),
            last_error: None,
        },
        cx,
    );
}
