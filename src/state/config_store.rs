use std::collections::HashSet;
#[cfg(not(target_family = "wasm"))]
use std::io::{Read as _, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(not(target_family = "wasm"))]
use atomic_write_file::AtomicWriteFile;
use gpui_kit::component::scroll::ScrollbarMode;
use gpui_kit::{App, BorrowAppContext, Global, Task};
use serde::{Deserialize, Serialize};
#[cfg(test)]
use tempfile::tempdir;

#[cfg(not(target_family = "wasm"))]
use crate::paths::ensure_parent_dir;
#[cfg(feature = "notifications")]
use crate::state::records::NotificationInboxItem;
#[cfg(feature = "floating-ui")]
use crate::state::records::PersistedPalette;
#[cfg(feature = "desktop-widgets")]
use crate::state::records::PersistedWidget;
use crate::{
    errors::AppError,
    foundation::identity::{LOCALE_EN, LOCALE_ZH_CN},
    paths::AppPaths,
    routes::AppRoute,
    state::records::TelemetryMode,
};

const DEBOUNCE_MS: u64 = 300;

#[cfg(not(target_family = "wasm"))]
const MAX_STATE_FILE_BYTES: u64 = 1024 * 1024;

pub const APP_STATE_VERSION: u32 = 1;

const MAX_PLAUSIBLE_DIM: f32 = 100_000.0;

pub struct AppState {
    paths: AppPaths,
    config: AppConfig,
    last_load_error: Option<String>,
    last_save_error: Option<String>,
    dirty: bool,
    last_flushed_bytes: Vec<u8>,
    flush_generation: Arc<AtomicU64>,
    save_scheduled: bool,
    in_flight_save: Option<Task<()>>,
}

impl Global for AppState {}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AppConfig {
    pub version: u32,
    pub theme: String,
    pub scrollbar_show: Option<ScrollbarMode>,
    pub locale: Option<String>,
    pub active_route: AppRoute,
    pub sidebar_collapsed: bool,
    #[cfg(feature = "notifications")]
    #[serde(default = "default_true")]
    pub native_notifications_enabled: bool,
    #[serde(default = "default_true")]
    pub global_shortcut_enabled: bool,
    pub first_run_completed: bool,
    #[cfg(feature = "notifications")]
    #[serde(default)]
    pub notification_inbox: Vec<NotificationInboxItem>,
    pub window_bounds: Option<PersistedWindowBounds>,
    #[serde(default)]
    pub granted_permissions: HashSet<String>,
    #[serde(default)]
    pub denied_permissions: HashSet<String>,
    #[cfg(feature = "updater")]
    #[serde(default = "default_stable")]
    pub update_channel: String,
    #[cfg(feature = "updater")]
    #[serde(default)]
    pub last_update_check: Option<String>,
    #[serde(default = "default_show_frame_time")]
    pub show_frame_time: bool,
    #[cfg(feature = "floating-ui")]
    #[serde(default)]
    pub floating_palettes: Vec<PersistedPalette>,
    #[serde(default)]
    pub mic_device_id: Option<String>,
    #[serde(default)]
    pub mic_gain_db: f32,
    #[serde(default)]
    #[cfg(feature = "desktop-widgets")]
    pub widgets_layout: Vec<PersistedWidget>,
    #[serde(default)]
    pub bluetooth_monitoring_enabled: bool,
    #[cfg(feature = "updater")]
    #[serde(default)]
    pub update_check_on_startup: bool,
    #[serde(default)]
    pub telemetry_mode: TelemetryMode,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PersistedWindowBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    #[serde(default)]
    pub display_id: Option<String>,
    #[serde(default)]
    pub state: PersistedWindowState,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PersistedWindowState {
    #[default]
    Windowed,
    Maximized,
    Fullscreen,
}

impl PersistedWindowBounds {
    fn is_plausible(&self) -> bool {
        self.x.is_finite()
            && self.y.is_finite()
            && self.width.is_finite()
            && self.height.is_finite()
            && self.width > 0.0
            && self.height > 0.0
            && self.width <= MAX_PLAUSIBLE_DIM
            && self.height <= MAX_PLAUSIBLE_DIM
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: APP_STATE_VERSION,
            theme: "Default Light".to_string(),
            scrollbar_show: None,
            locale: None,
            active_route: AppRoute::default(),
            sidebar_collapsed: false,
            #[cfg(feature = "notifications")]
            native_notifications_enabled: true,
            global_shortcut_enabled: true,
            first_run_completed: false,
            #[cfg(feature = "notifications")]
            notification_inbox: Vec::new(),
            window_bounds: None,
            granted_permissions: HashSet::new(),
            denied_permissions: HashSet::new(),
            #[cfg(feature = "updater")]
            update_channel: default_stable(),
            #[cfg(feature = "updater")]
            last_update_check: None,
            show_frame_time: default_show_frame_time(),
            #[cfg(feature = "floating-ui")]
            floating_palettes: Vec::new(),
            mic_device_id: None,
            mic_gain_db: 0.0,
            #[cfg(feature = "desktop-widgets")]
            widgets_layout: Vec::new(),
            bluetooth_monitoring_enabled: false,
            #[cfg(feature = "updater")]
            update_check_on_startup: false,
            telemetry_mode: TelemetryMode::default(),
        }
    }
}

impl AppConfig {
    pub fn normalized(&mut self) {
        if let Some(locale) = &self.locale
            && locale != LOCALE_EN
            && locale != LOCALE_ZH_CN
        {
            self.locale = Some(LOCALE_EN.to_string());
        }
        if let Some(bounds) = &self.window_bounds
            && !bounds.is_plausible()
        {
            self.window_bounds = None;
        }
    }
}

fn default_true() -> bool {
    true
}

#[cfg(feature = "updater")]
fn default_stable() -> String {
    "stable".to_string()
}

fn default_show_frame_time() -> bool {
    cfg!(debug_assertions)
}

pub fn initialize(cx: &mut App) {
    let paths = match AppPaths::new() {
        Ok(paths) => paths,
        #[cfg(target_family = "wasm")]
        Err(_) => AppPaths::fallback(),
        #[cfg(not(target_family = "wasm"))]
        Err(err) => {
            tracing::error!(target: "gpui_starter::app_state", error = %err, "failed to initialize app paths");
            return;
        }
    };

    #[cfg(target_family = "wasm")]
    let (config, last_load_error) = (AppConfig::default(), None);
    #[cfg(not(target_family = "wasm"))]
    let (config, last_load_error) = load_config(&paths.state_file);
    tracing::info!(
        target: "gpui_starter::app_state",
        state_file = %paths.state_file.display(),
        config_dir = %paths.config_dir.display(),
        data_dir = %paths.data_dir.display(),
        log_dir = %paths.log_dir.display(),
        last_load_error = ?last_load_error,
        "loaded app state"
    );

    let initial_bytes = serialize_config(&config).unwrap_or_default();

    cx.set_global(AppState {
        paths,
        config,
        last_load_error,
        last_save_error: None,
        dirty: false,
        last_flushed_bytes: initial_bytes,
        flush_generation: Arc::new(AtomicU64::new(0)),
        save_scheduled: false,
        in_flight_save: None,
    });
}

pub fn config(cx: &App) -> AppConfig {
    cx.try_global::<AppState>()
        .map(|s| s.config.clone())
        .unwrap_or_default()
}

pub fn config_handle(cx: &App) -> Option<&AppConfig> {
    cx.try_global::<AppState>().map(|s| &s.config)
}

pub fn with_config<R>(cx: &App, f: impl FnOnce(&AppConfig) -> R) -> R {
    match cx.try_global::<AppState>() {
        Some(state) => f(&state.config),
        None => f(&AppConfig::default()),
    }
}

#[cfg(feature = "updater")]
pub fn update_channel(cx: &App) -> String {
    with_config(cx, |c| c.update_channel.clone())
}

pub fn load_error(cx: &App) -> Option<String> {
    cx.try_global::<AppState>()
        .and_then(|s| s.last_load_error.clone())
}

pub fn save_error(cx: &App) -> Option<String> {
    cx.try_global::<AppState>()
        .and_then(|s| s.last_save_error.clone())
}

pub fn paths(cx: &App) -> AppPaths {
    cx.try_global::<AppState>()
        .map(|s| s.paths.clone())
        .unwrap_or_else(|| {
            tracing::error!(target: "gpui_starter::app_state", "AppState not initialized, using fallback paths");
            #[cfg(target_family = "wasm")]
            {
                AppPaths::fallback()
            }
            #[cfg(not(target_family = "wasm"))]
            {
                AppPaths::new().unwrap_or_else(|err| {
                    tracing::error!(
                        target: "gpui_starter::app_state",
                        error = %err,
                        "app paths unavailable; degrading to empty paths"
                    );
                    AppPaths {
                        config_dir: PathBuf::new(),
                        data_dir: PathBuf::new(),
                        cache_dir: PathBuf::new(),
                        log_dir: PathBuf::new(),
                        runtime_dir: PathBuf::new(),
                        state_file: PathBuf::new(),
                    }
                })
            }
        })
}

pub fn update_config(cx: &mut App, update: impl FnOnce(&mut AppConfig)) {
    if cx.try_global::<AppState>().is_none() {
        tracing::warn!(target: "gpui_starter::app_state", "attempted to update app state before initialization");
        return;
    }

    cx.update_global::<AppState, _>(|state, _cx| {
        update(&mut state.config);
        state.config.normalized();
        state.dirty = true;
    });

    arm_debounce(cx);
}

pub fn force_save(cx: &mut App) {
    if cx.try_global::<AppState>().is_none() {
        return;
    }

    cx.update_global::<AppState, _>(|state, _cx| {
        state.save_scheduled = false;
        state.in_flight_save = None;
        state.flush_generation.fetch_add(1, Ordering::Release);

        if !state.dirty {
            return;
        }
        if let Some((path, bytes)) = prepare_flush(state) {
            let result = save_config(&path, &bytes, None);
            let _ = commit_flush(state, bytes, result);
        }
    });
}

fn arm_debounce(cx: &mut App) {
    let already_armed = cx.update_global::<AppState, _>(|state, _cx| {
        if state.save_scheduled {
            return true;
        }
        state.save_scheduled = true;
        false
    });
    if already_armed {
        return;
    }

    let bg = cx.background_executor().clone();
    let task = cx.spawn(async move |cx| {
        bg.timer(std::time::Duration::from_millis(DEBOUNCE_MS))
            .await;

        let request = cx.update(|cx| {
            cx.update_global::<AppState, _>(|state, _cx| {
                state.save_scheduled = false;
                if !state.dirty {
                    return None;
                }
                let generation = state.flush_generation.load(Ordering::Relaxed);
                let latest_generation = state.flush_generation.clone();
                prepare_flush(state).map(|flush| (flush, generation, latest_generation))
            })
        });

        let Some(((path, bytes), generation, latest_generation)) = request else {
            return;
        };

        let write_bytes = bytes.clone();
        let result = bg
            .spawn(async move {
                save_config(&path, &write_bytes, Some((&latest_generation, generation)))
            })
            .await;

        cx.update(|cx| {
            let needs_rearm =
                cx.update_global::<AppState, _>(|state, _cx| commit_flush(state, bytes, result));
            if needs_rearm {
                arm_debounce(cx);
            }
        });
    });

    cx.update_global::<AppState, _>(|state, _cx| {
        state.in_flight_save = Some(task);
    });
}

fn prepare_flush(state: &mut AppState) -> Option<(PathBuf, Vec<u8>)> {
    let new_bytes = match serialize_config(&state.config) {
        Ok(bytes) => bytes,
        Err(err) => {
            let error = err.to_string();
            tracing::error!(
                target: "gpui_starter::app_state",
                error = %error,
                "failed to serialize app state"
            );
            state.last_save_error = Some(error);
            return None;
        }
    };

    if new_bytes == state.last_flushed_bytes {
        state.dirty = false;
        return None;
    }

    Some((state.paths.state_file.clone(), new_bytes))
}

fn commit_flush(
    state: &mut AppState,
    written_bytes: Vec<u8>,
    result: Result<bool, AppError>,
) -> bool {
    match result {
        Ok(true) => {
            state.last_save_error = None;
            let current = serialize_config(&state.config).unwrap_or_default();
            if current == written_bytes {
                state.dirty = false;
                state.last_flushed_bytes = written_bytes;
                tracing::debug!(
                    target: "gpui_starter::app_state",
                    state_file = %state.paths.state_file.display(),
                    "persisted app state"
                );
                false
            } else {
                state.dirty = true;
                tracing::debug!(
                    target: "gpui_starter::app_state",
                    "config changed during flush; will re-flush on next debounce"
                );
                true
            }
        }
        Ok(false) => {
            tracing::debug!(
                target: "gpui_starter::app_state",
                "background flush superseded before commit; rename abandoned"
            );
            state.dirty
        }
        Err(err) => {
            let error = err.to_string();
            tracing::error!(
                target: "gpui_starter::app_state",
                error = %error,
                "failed to persist app state"
            );
            state.last_save_error = Some(error);
            false
        }
    }
}

#[cfg(not(target_family = "wasm"))]
fn load_config(path: &Path) -> (AppConfig, Option<String>) {
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            let default_bytes = serialize_config(&AppConfig::default()).unwrap_or_default();
            if let Err(write_err) = save_config(path, &default_bytes, None) {
                tracing::warn!(
                    target: "gpui_starter::app_state",
                    error = %write_err,
                    "failed to write the default state file on first run"
                );
            }
            return (AppConfig::default(), None);
        }
        Err(err) => return state_read_error(path, err),
    };

    match file.metadata() {
        Ok(meta) if meta.len() > MAX_STATE_FILE_BYTES => {
            quarantine_bad_config(path);
            return oversized_state_error(path);
        }
        Ok(_) => {}
        Err(err) => return state_read_error(path, err),
    }

    let mut json = String::new();
    if let Err(err) = file
        .take(MAX_STATE_FILE_BYTES + 1)
        .read_to_string(&mut json)
    {
        return state_read_error(path, err);
    }
    if json.len() as u64 > MAX_STATE_FILE_BYTES {
        quarantine_bad_config(path);
        return oversized_state_error(path);
    }

    match serde_json::from_str::<AppConfig>(&json) {
        Ok(config) => {
            if config.version > APP_STATE_VERSION {
                quarantine_bad_config(path);
                return (
                    AppConfig::default(),
                    Some(
                        AppError::StateParse {
                            path: path.to_path_buf(),
                            details: format!(
                                "state file version {} is newer than this build's {}; \
                                 original preserved as .bad",
                                config.version, APP_STATE_VERSION
                            ),
                        }
                        .to_string(),
                    ),
                );
            }
            crate::state::config_validation::validate_config(&config);
            let mut config = crate::state::migrations::migrate(config);
            config.normalized();
            (config, None)
        }
        Err(err) => {
            quarantine_bad_config(path);
            (
                AppConfig::default(),
                Some(
                    AppError::StateParse {
                        path: path.to_path_buf(),
                        details: err.to_string(),
                    }
                    .to_string(),
                ),
            )
        }
    }
}

#[cfg(not(target_family = "wasm"))]
fn state_read_error(path: &Path, err: std::io::Error) -> (AppConfig, Option<String>) {
    (
        AppConfig::default(),
        Some(
            AppError::StateRead {
                path: path.to_path_buf(),
                details: err.to_string(),
            }
            .to_string(),
        ),
    )
}

#[cfg(not(target_family = "wasm"))]
fn oversized_state_error(path: &Path) -> (AppConfig, Option<String>) {
    (
        AppConfig::default(),
        Some(
            AppError::StateParse {
                path: path.to_path_buf(),
                details: format!("file exceeds the {MAX_STATE_FILE_BYTES}-byte cap"),
            }
            .to_string(),
        ),
    )
}

fn serialize_config(config: &AppConfig) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec_pretty(config)
}

fn save_config(
    path: &Path,
    json_bytes: &[u8],
    superseded_by: Option<(&AtomicU64, u64)>,
) -> Result<bool, AppError> {
    #[cfg(target_family = "wasm")]
    {
        let _ = (path, json_bytes, superseded_by);
        return Ok(true);
    }
    #[cfg(not(target_family = "wasm"))]
    {
        ensure_parent_dir(path)?;
        #[cfg_attr(not(target_family = "unix"), allow(unused_mut))]
        let mut options = AtomicWriteFile::options();
        // why: the rename commit replaces a planted symlink instead of writing through it.
        #[cfg(target_family = "unix")]
        {
            use atomic_write_file::unix::OpenOptionsExt as _;
            use std::os::unix::fs::OpenOptionsExt as _;
            options.mode(0o600).preserve_mode(false);
        }
        let mut file = options.open(path).map_err(|err| AppError::StateWrite {
            path: path.to_path_buf(),
            details: err.to_string(),
        })?;
        file.write_all(json_bytes)
            .map_err(|err| AppError::StateWrite {
                path: path.to_path_buf(),
                details: err.to_string(),
            })?;
        file.write_all(b"\n").map_err(|err| AppError::StateWrite {
            path: path.to_path_buf(),
            details: err.to_string(),
        })?;
        if let Some((latest_generation, generation)) = superseded_by
            && latest_generation.load(Ordering::Acquire) != generation
        {
            return Ok(false);
        }
        file.commit().map_err(|err| AppError::StateWrite {
            path: path.to_path_buf(),
            details: err.to_string(),
        })?;
        Ok(true)
    }
}

#[cfg(not(target_family = "wasm"))]
fn quarantine_bad_config(path: &Path) {
    if !path.exists() {
        return;
    }
    let quarantine_path = path.with_extension("json.bad");
    if let Err(err) = std::fs::rename(path, &quarantine_path) {
        tracing::warn!(
            target: "gpui_starter::app_state",
            source = %path.display(),
            target_path = %quarantine_path.display(),
            error = %err,
            "failed to quarantine corrupt app state"
        );
    }
}

#[cfg(test)]
pub(crate) fn install_for_tests(config: AppConfig, cx: &mut App) {
    let dir = tempdir().expect("temp dir for test state").keep();
    let state_file = dir.join("state.json");
    let paths = AppPaths {
        config_dir: dir.clone(),
        data_dir: dir.clone(),
        cache_dir: dir.clone(),
        log_dir: dir.clone(),
        runtime_dir: dir,
        state_file,
    };
    let flushed = serialize_config(&config).unwrap_or_default();
    cx.set_global(AppState {
        paths,
        config,
        last_load_error: None,
        last_save_error: None,
        dirty: false,
        last_flushed_bytes: flushed,
        flush_generation: Arc::new(AtomicU64::new(0)),
        save_scheduled: false,
        in_flight_save: None,
    });
}

#[cfg(test)]
#[path = "config_store.test.rs"]
mod config_store_test;
