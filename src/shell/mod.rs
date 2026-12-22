#[cfg(feature = "auth-core")]
pub mod account_menu;
pub mod menus;
pub mod page;
pub mod root;
pub mod route;
pub mod status_bar;
pub mod title_bar;
// why: tray-icon 0.24 needs a GTK loop that gpui does not run, so Linux has no tray.
#[cfg(all(
    any(target_os = "macos", target_os = "windows"),
    feature = "platform-pack"
))]
pub mod tray;
#[cfg(target_family = "wasm")]
pub mod web;
