pub mod accessibility;
#[cfg(feature = "audio")]
pub mod audio;
pub mod auth;
#[cfg(all(not(target_family = "wasm"), feature = "auth-social"))]
pub mod auth_social;
pub mod auth_ui;
pub mod commands;
pub mod connectivity;
pub mod crash_report;
pub mod desktop_actions;
pub mod error_surface;
pub mod first_run;
pub mod i18n;
pub mod logging;
#[cfg(feature = "microphone")]
pub mod microphone;
pub mod notifications;
// query module is provided by the gpui_query (v2) crate
pub mod secure_storage;
pub mod session;
pub mod storage;
#[cfg(feature = "gallery")]
pub mod streaming;
#[cfg(feature = "system-controls")]
pub mod system_controls;
pub mod tasks;
pub mod telemetry;
pub mod tokio_runtime;
pub mod undo_stack;
pub mod updater;

#[cfg(test)]
#[path = "globals_budget.test.rs"]
mod globals_budget_test;
