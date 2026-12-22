use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

mod defer;
mod spec;
pub(crate) mod state;
#[cfg(target_os = "linux")]
pub(crate) mod wayland;

pub use defer::spawn_floating_after_displays;
pub use spec::{FloatSurface, LayerShellSpec, WidgetLayer};
pub use state::init;
#[cfg(target_os = "linux")]
pub use wayland::is_layer_shell_unsupported;

pub(crate) const LOG: &str = "gpui_starter::ui::floating::layer_shell";

static ANNOUNCED_IGNORED: AtomicBool = AtomicBool::new(false);

pub(crate) fn note_ignored_once() {
    if !ANNOUNCED_IGNORED.swap(true, Ordering::Relaxed) {
        tracing::info!(
            target: LOG,
            "layer_shell request ignored: not a Wayland session or no screen anchor"
        );
    }
}
