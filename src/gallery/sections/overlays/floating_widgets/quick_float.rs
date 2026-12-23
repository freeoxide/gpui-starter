use gpui_kit::App;

use crate::shortcuts::{self, RegistryError};
use crate::ui::floating::close_floating;

pub fn toggle_quick_float(cx: &mut App) {
    if let Some(handle) = super::entry_handle(super::dictation::DICTATION_ID, cx) {
        close_floating(&handle, cx);
        return;
    }
    if let Err(err) = super::spawn_dictation(cx) {
        tracing::warn!(
            target: "gpui_starter::gallery",
            error = %err,
            "quick float failed to open"
        );
    }
}

pub fn install_quick_float(cx: &mut App) -> Result<(), RegistryError> {
    shortcuts::set_handler(shortcuts::QUICK_FLOAT, toggle_quick_float, cx)
}

#[cfg(test)]
#[path = "quick_float.test.rs"]
mod quick_float_test;
