use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type", content = "payload")]
pub enum ForwardedCommand {
    ShowWindow,
    HideWindow,
    TogglePalette,
    Quit,
    ReloadConfig,
    DeepLink(String),
}

impl ForwardedCommand {
    pub fn label(&self) -> &'static str {
        match self {
            Self::ShowWindow => "show_window",
            Self::HideWindow => "hide_window",
            Self::TogglePalette => "toggle_palette",
            Self::Quit => "quit",
            Self::ReloadConfig => "reload_config",
            Self::DeepLink(_) => "deep_link",
        }
    }
}
