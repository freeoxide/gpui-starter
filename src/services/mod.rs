pub mod accessibility;
pub mod actions;
#[cfg(feature = "audio")]
pub mod audio;
#[cfg(feature = "auth-core")]
pub mod auth;
#[cfg(all(not(target_family = "wasm"), feature = "auth-social"))]
pub mod auth_social;
#[cfg(feature = "auth-core")]
pub mod auth_ui;
pub mod commands;
pub mod connectivity;
pub mod crash_report;
pub mod desktop_actions;
pub mod error_surface;
pub mod first_run;
pub mod i18n;
pub mod keys;
pub mod lifecycle;
pub mod locale;
pub mod logging;
#[cfg(feature = "microphone")]
pub mod microphone;
#[cfg(feature = "notifications")]
pub mod notifications;
#[cfg(feature = "auth-core")]
pub mod secure_storage;
#[cfg(feature = "auth-core")]
pub mod session;
#[cfg(feature = "storage-sqlite")]
pub mod storage;
#[cfg(feature = "gallery")]
pub mod streaming;
#[cfg(feature = "system-controls")]
pub mod system_controls;
pub mod tasks;
pub mod telemetry;
pub mod theme;
pub mod tokio_runtime;
pub mod undo_stack;
#[cfg(feature = "updater")]
pub mod updater;

#[cfg(test)]
#[path = "globals_budget.test.rs"]
mod globals_budget_test;
