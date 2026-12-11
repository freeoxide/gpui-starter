pub mod clock;
#[cfg(all(target_os = "windows", feature = "platform-pack"))]
pub mod deep_link_registration;
#[cfg(feature = "platform-pack")]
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
#[cfg(all(target_os = "windows", feature = "platform-pack"))]
pub mod toast_identity;
#[cfg(target_family = "wasm")]
pub mod web;
#[cfg(all(target_os = "windows", feature = "platform-pack"))]
pub mod win_toast;
