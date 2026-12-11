// Auto-trait analysis of wgpu 29's type graph exceeds the default 128 on
// nightly (rust-lang/rust#159228); 256 suffices, the old 8192 masked real bugs.
#![recursion_limit = "256"]
#![allow(
    clippy::map_unwrap_or,
    clippy::let_unit_value,
    clippy::explicit_auto_deref,
    clippy::unnecessary_sort_by,
    clippy::type_complexity,
    clippy::derivable_impls,
    clippy::collapsible_if,
    clippy::if_same_then_else,
    clippy::too_many_arguments,
    clippy::let_and_return,
    clippy::map_flatten,
    clippy::new_ret_no_self,
    clippy::enum_variant_names,
    clippy::unnecessary_map_or,
    clippy::needless_borrow,
    clippy::new_without_default,
    clippy::unneeded_wildcard_pattern,
    clippy::redundant_closure_call
)]

// Must stay at the crate root: rust_i18n::t! (also emitted inside gpui-form
// derive output) resolves crate::_rust_i18n_t! relative to this module.
rust_i18n::i18n!("locales", fallback = "en");

pub mod app;
pub mod features;
pub mod foundation;
#[cfg(feature = "gallery")]
pub mod gallery;
#[cfg(feature = "storage-sqlite")]
pub mod persistence;
pub mod platform;
pub mod runtime;
pub mod services;
pub mod shell;
pub mod state;
pub mod ui;
pub mod web;

pub use app::lifecycle;
pub use foundation::{errors, ids, time};
// SQLite migrations are native-only (no rusqlite on wasm).
#[cfg(all(not(target_family = "wasm"), feature = "storage-sqlite"))]
pub use persistence::sqlite::db_migrations;
#[cfg(all(
    any(target_os = "macos", target_os = "windows"),
    feature = "platform-pack"
))]
pub use platform::desktop_shell::tray;
pub use platform::filesystem::paths;
pub use platform::input::shortcuts;
pub use platform::ipc;
pub use platform::process::single_instance;
pub use runtime::{capabilities, events};
#[cfg(feature = "audio")]
pub use services::audio;
#[cfg(all(not(target_family = "wasm"), feature = "auth-social"))]
pub use services::auth_social;
#[cfg(feature = "microphone")]
pub use services::microphone;
#[cfg(feature = "notifications")]
pub use services::notifications;
#[cfg(feature = "storage-sqlite")]
pub use services::storage;
#[cfg(feature = "system-controls")]
pub use services::system_controls;
#[cfg(feature = "updater")]
pub use services::updater;
pub use services::{
    accessibility, commands, connectivity, crash_report, desktop_actions, error_surface, first_run,
    i18n, logging, tasks, telemetry, undo_stack,
};
#[cfg(feature = "auth-core")]
pub use services::{auth, auth_ui, secure_storage, session};
pub use shell::route as routes;
pub use shell::{menus, page, root, status_bar, title_bar};
pub use state::config_store as app_state;
