use serde::{Deserialize, Serialize};

#[cfg(feature = "notifications")]
use crate::{ids::NotificationId, time::AppTimestamp};

#[cfg(feature = "notifications")]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotificationInboxItem {
    pub id: NotificationId,
    pub created_at: AppTimestamp,
    pub title: String,
    pub body: String,
    pub read: bool,
    pub backend: String,
    pub error_summary: Option<String>,
}

#[cfg(feature = "floating-ui")]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PersistedPalette {
    pub id: String,
    pub open: bool,
    pub surface: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub color: Option<String>,
    pub note: Option<String>,
}

#[cfg(feature = "desktop-widgets")]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PersistedWidget {
    pub kind: String,
    pub enabled: bool,
    pub placement: String,
    pub always_on_top: bool,
    pub click_through: bool,
    pub layer: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TelemetryMode {
    #[default]
    Disabled,
    LocalOnly,
    Remote,
}
