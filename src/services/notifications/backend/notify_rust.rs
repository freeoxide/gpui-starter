use async_trait::async_trait;

use super::NotificationBackend;
use crate::notifications::{
    APP_DISPLAY_NAME, NotificationBackendKind, NotificationCapabilities,
    NotificationPermissionState, NotificationRequest,
};
#[cfg(target_os = "linux")]
use std::path::{Path, PathBuf};

#[cfg(target_os = "linux")]
use crate::notifications::{APP_ICON_NAME, DESKTOP_ENTRY_ID};

#[cfg(all(test, target_os = "linux"))]
#[path = "notify_rust.test.rs"]
mod notify_rust_test;

const LOG: &str = "gpui_starter::notifications::notify_rust";

pub struct NotifyRustBackend;

impl NotifyRustBackend {
    pub fn new() -> Self {
        Self
    }
}

#[cfg(target_os = "linux")]
fn resolve_app_icon() -> String {
    static RESOLVED: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    RESOLVED
        .get_or_init(|| {
            std::env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(probe_app_icon))
                .unwrap_or_else(|| APP_ICON_NAME.to_string())
        })
        .clone()
}

#[cfg(target_os = "linux")]
fn probe_app_icon(exe_dir: &Path) -> String {
    icon_candidates(exe_dir)
        .into_iter()
        .find(|candidate| candidate.is_file())
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| APP_ICON_NAME.to_string())
}

#[cfg(target_os = "linux")]
fn icon_candidates(exe_dir: &Path) -> Vec<PathBuf> {
    const SIZES: [u32; 5] = [48, 64, 128, 256, 512];
    let hicolor_roots = [
        exe_dir
            .parent()
            .map(|parent| parent.join("share/icons/hicolor")),
        Some(exe_dir.join("hicolor")),
    ];
    let mut candidates = Vec::with_capacity(SIZES.len() * 2 + 1);
    for root in hicolor_roots.into_iter().flatten() {
        for size in SIZES {
            candidates.push(root.join(format!("{size}x{size}/apps/{APP_ICON_NAME}.png")));
        }
    }
    candidates.push(exe_dir.join(format!("resources/{APP_ICON_NAME}.png")));
    candidates
}

#[cfg(target_os = "linux")]
fn notify_rust_notification(request: &NotificationRequest) -> notify_rust::Notification {
    let mut notification = notify_rust::Notification::new();
    notification
        .appname(APP_DISPLAY_NAME)
        .summary(&request.title)
        .body(&request.body);

    // why: the daemon never looks up .appname; the desktop-entry hint resolves icon and app name.
    notification.hint(notify_rust::Hint::DesktopEntry(
        DESKTOP_ENTRY_ID.to_string(),
    ));

    notification.icon(&resolve_app_icon());

    // why: GNOME suppresses Normal urgency under DND, mute, busy and fullscreen; only Critical pierces.
    notification.urgency(match request.importance {
        crate::notifications::NotificationImportance::BackgroundWorthy => {
            notify_rust::Urgency::Critical
        }
        crate::notifications::NotificationImportance::ForegroundOnly => {
            notify_rust::Urgency::Normal
        }
    });

    if request.play_sound {
        notification.sound_name("default");
    }
    notification
}

#[async_trait]
impl NotificationBackend for NotifyRustBackend {
    fn kind(&self) -> NotificationBackendKind {
        NotificationBackendKind::NotifyRust
    }

    fn capabilities(&self) -> NotificationCapabilities {
        NotificationCapabilities {
            can_request_permission: false,
            can_read_permission_state: false,
            can_send_immediate_native: true,
            can_send_interactive: false,
            requires_packaged_runtime: cfg!(target_os = "windows"),
        }
    }

    async fn refresh_permission_state(&self) -> NotificationPermissionState {
        NotificationPermissionState::Unsupported
    }

    async fn request_permission(&self) -> NotificationPermissionState {
        NotificationPermissionState::Unsupported
    }

    async fn send(&self, request: &NotificationRequest) -> anyhow::Result<()> {
        tracing::info!(
            target: LOG,
            title = %request.title,
            importance = %request.importance,
            "sending notification through notify-rust"
        );

        #[cfg(target_os = "linux")]
        let notification = notify_rust_notification(request);
        #[cfg(not(target_os = "linux"))]
        let notification = {
            let mut notification = notify_rust::Notification::new();
            notification
                .appname(APP_DISPLAY_NAME)
                .summary(&request.title)
                .body(&request.body);
            if request.play_sound {
                notification.sound_name("default");
            }
            notification
        };

        #[cfg(target_os = "linux")]
        {
            // why: show_async() runs on zbus's executor; the sync show() would block_on and park this executor.
            match notification.show_async().await {
                Ok(_) => {
                    tracing::info!(target: LOG, "notify-rust send succeeded");
                    Ok(())
                }
                Err(err) => {
                    tracing::warn!(target: LOG, error = %err, "notify-rust send failed");
                    Err(err.into())
                }
            }
        }
        #[cfg(not(target_os = "linux"))]
        {
            match notification.show() {
                Ok(_) => {
                    tracing::info!(target: LOG, "notify-rust send succeeded");
                    Ok(())
                }
                Err(err) => {
                    tracing::warn!(target: LOG, error = %err, "notify-rust send failed");
                    Err(err.into())
                }
            }
        }
    }
}
