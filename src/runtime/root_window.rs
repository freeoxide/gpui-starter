use gpui_kit::{AnyWindowHandle, App, Global};

// why: active_window() resolves via thread-local GetActiveWindow() on Windows, so keep the root.
#[derive(Clone, Copy)]
pub struct RootWindow(pub AnyWindowHandle);

impl Global for RootWindow {}

pub fn root_window(cx: &App) -> Option<AnyWindowHandle> {
    cx.try_global::<RootWindow>().map(|root| root.0)
}
