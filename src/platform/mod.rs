pub mod clock;
#[cfg(target_os = "windows")]
pub mod deep_link_registration;
pub mod desktop_shell;
#[cfg(target_os = "linux")]
pub mod environment;
pub mod filesystem;
pub mod input;
pub mod ipc;
#[cfg(target_os = "macos")]
pub mod liquid_glass;
pub mod process;
#[cfg(all(not(target_family = "wasm"), feature = "system-controls"))]
pub mod system_controls;
#[cfg(target_os = "windows")]
pub mod toast_identity;
#[cfg(target_os = "windows")]
pub mod win_toast;
// Browser API bridges (clipboard, hash deep links, favicon/title,
// connectivity events) — wasm32-unknown-unknown only.
#[cfg(target_family = "wasm")]
pub mod web;
