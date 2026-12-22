#![cfg(all(feature = "notifications-portal", target_os = "linux"))]

use async_trait::async_trait;

use super::NotificationBackend;
use crate::notifications::{
    APP_ICON_NAME, DESKTOP_ENTRY_ID, NotificationBackendKind, NotificationCapabilities,
    NotificationPermissionState, NotificationRequest,
};

#[cfg(test)]
#[path = "portal.test.rs"]
mod portal_test;

const LOG: &str = "gpui_starter::notifications::portal";

pub struct PortalBackend;

impl PortalBackend {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl NotificationBackend for PortalBackend {
    fn kind(&self) -> NotificationBackendKind {
        NotificationBackendKind::Portal
    }

    fn capabilities(&self) -> NotificationCapabilities {
        NotificationCapabilities {
            can_request_permission: false,
            can_read_permission_state: false,
            can_send_immediate_native: true,
            can_send_interactive: false,
            requires_packaged_runtime: true,
        }
    }

    async fn refresh_permission_state(&self) -> NotificationPermissionState {
        NotificationPermissionState::Unsupported
    }

    async fn request_permission(&self) -> NotificationPermissionState {
        NotificationPermissionState::Unsupported
    }

    async fn send(&self, request: &NotificationRequest) -> anyhow::Result<()> {
        tracing::info!(target: LOG, title = %request.title, "sending notification through the XDG portal");

        let proxy = ashpd::desktop::notification::NotificationProxy::new().await?;
        let notification = portal_notification(request);
        match proxy.add_notification(DESKTOP_ENTRY_ID, notification).await {
            Ok(()) => {
                tracing::info!(target: LOG, "portal notification accepted");
                Ok(())
            }
            Err(err) => {
                tracing::warn!(target: LOG, error = %err, "portal notification send failed");
                Err(err.into())
            }
        }
    }
}

fn portal_notification(
    request: &NotificationRequest,
) -> ashpd::desktop::notification::Notification {
    ashpd::desktop::notification::Notification::new(&request.title)
        .body(request.body.as_str())
        // why: the portal spec deprecates byte icons; a themed name resolves through the flatpak icon export.
        .icon(ashpd::desktop::Icon::with_names([APP_ICON_NAME]))
}
