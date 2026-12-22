use gpui_kit::{App, Global, Role, SharedString, StatefulInteractiveElement, accesskit::Live};

use crate::capabilities::CapabilityStatus;

pub trait A11yExt: StatefulInteractiveElement {
    fn a11y(self, role: Role, label: impl Into<SharedString>) -> Self {
        self.role(role).aria_label(label)
    }

    fn a11y_live(self, politeness: Live) -> Self {
        self.a11y_synthetic_children(move |builder| {
            builder.parent_node().set_live(politeness);
        })
    }
}

impl<T: StatefulInteractiveElement> A11yExt for T {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessibilitySnapshot {
    pub accesskit_linked: bool,
    pub bridge_enabled: bool,
    pub status: String,
    pub active_windows: usize,
    pub total_windows: usize,
}

impl Global for AccessibilitySnapshot {}

impl Default for AccessibilitySnapshot {
    fn default() -> Self {
        observe(bridge_available(), 0, 0)
    }
}

fn bridge_available() -> bool {
    cfg!(not(target_family = "wasm"))
}

fn observe(
    bridge_available: bool,
    active_windows: usize,
    total_windows: usize,
) -> AccessibilitySnapshot {
    let bridge_enabled = bridge_available && active_windows > 0;
    let status = if !bridge_available {
        "no accesskit bridge in the wasm gpui stack".to_string()
    } else if bridge_enabled {
        format!("accesskit bridge active in {active_windows} of {total_windows} windows")
    } else {
        "accesskit bridge ready; no assistive technology connected".to_string()
    };
    AccessibilitySnapshot {
        accesskit_linked: bridge_available,
        bridge_enabled,
        status,
        active_windows,
        total_windows,
    }
}

pub fn refresh(cx: &mut App) {
    let total_windows = cx.windows().len();
    let mut active_windows = 0;
    for handle in cx.windows() {
        let active = handle
            .update(cx, |_, window, _| window.is_a11y_active())
            .unwrap_or(false);
        active_windows += usize::from(active);
    }
    cx.set_global(observe(bridge_available(), active_windows, total_windows));
}

pub fn snapshot(cx: &App) -> AccessibilitySnapshot {
    cx.try_global::<AccessibilitySnapshot>()
        .cloned()
        .unwrap_or_default()
}

pub fn capability_status(bridge_available: bool) -> CapabilityStatus {
    if bridge_available {
        CapabilityStatus {
            supported: true,
            enabled: true,
            degraded: false,
            reason: Some(
                "accesskit bridge activates per window when assistive technology connects".into(),
            ),
            last_error: None,
        }
    } else {
        CapabilityStatus {
            supported: false,
            enabled: false,
            degraded: false,
            reason: Some("accesskit bridge unavailable on wasm".into()),
            last_error: None,
        }
    }
}

pub fn initialize(cx: &mut App) {
    refresh(cx);
    let stored = snapshot(cx);
    crate::capabilities::set(
        crate::capabilities::Capability::ACCESSIBILITY,
        capability_status(stored.accesskit_linked),
        cx,
    );
    tracing::info!(
        target: "gpui_starter::accessibility",
        status = %stored.status,
        "accessibility initialized"
    );
}

#[cfg(test)]
#[path = "accessibility.test.rs"]
mod accessibility_test;
