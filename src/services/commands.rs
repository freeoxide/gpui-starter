use std::collections::HashMap;

use gpui_kit::component::{IconName, ThemeMode};
use gpui_kit::{App, Global, SharedString};
use serde::{Deserialize, Serialize};

use crate::{
    events::{self, AppEventKind},
    page::Page,
    routes::AppRoute,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CommandId {
    OpenHome,
    OpenForm,
    OpenSettings,
    OpenNotifications,
    OpenDiagnostics,
    OpenAbout,
    OpenSystemControls,
    ThemeLight,
    ThemeDark,
    StartDemoTask,
    CheckConnectivity,
    CopyDiagnostics,
    OpenLogsFolder,
    OpenConfigFolder,
    Undo,
    Redo,
    Restart,
    OpenMenubarCharts,
    StartTour,
    SignIn,
    SignOut,
    OpenDesktopWidgets,
}

#[derive(Clone, Debug)]
pub struct CommandAvailability {
    pub enabled: bool,
    pub disabled_reason: Option<SharedString>,
}

#[derive(Clone)]
pub struct CommandSpec {
    pub id: CommandId,
    pub title_key: &'static str,
    pub subtitle_key: &'static str,
    pub icon: IconName,
}

const MENUBAR_CHARTS_AVAILABLE: bool =
    cfg!(all(feature = "menubar-charts", not(target_family = "wasm")));

type Handler = fn(&mut App);

#[derive(Default)]
struct FeatureHandlers(HashMap<CommandId, Handler>);

impl Global for FeatureHandlers {}

pub fn set_handler(id: CommandId, handler: Handler, cx: &mut App) {
    cx.default_global::<FeatureHandlers>().0.insert(id, handler);
}

fn run_handler(id: CommandId, cx: &mut App) {
    let handler = cx
        .try_global::<FeatureHandlers>()
        .and_then(|handlers| handlers.0.get(&id).copied());
    match handler {
        Some(handler) => handler(cx),
        None => tracing::warn!(
            target: "gpui_starter::commands",
            command = ?id,
            "no handler registered for command"
        ),
    }
}

#[allow(
    clippy::match_like_matches_macro,
    reason = "cfg! expands to a literal, so a build without features looks like matches!"
)]
pub const fn is_included(id: CommandId) -> bool {
    match id {
        CommandId::OpenForm => cfg!(feature = "form"),
        CommandId::OpenNotifications => cfg!(feature = "notifications"),
        CommandId::OpenDiagnostics => cfg!(feature = "diagnostics"),
        CommandId::OpenSystemControls => cfg!(feature = "system-controls"),
        CommandId::StartTour => cfg!(feature = "tutorial"),
        CommandId::OpenDesktopWidgets => cfg!(feature = "desktop-widgets"),
        CommandId::OpenMenubarCharts => cfg!(feature = "menubar-charts"),
        CommandId::SignIn | CommandId::SignOut => cfg!(feature = "sign-in"),
        _ => true,
    }
}

pub fn included() -> impl Iterator<Item = &'static CommandSpec> {
    REGISTRY.iter().filter(|spec| is_included(spec.id))
}

pub fn availability(id: CommandId, cx: &App) -> CommandAvailability {
    match id {
        CommandId::OpenHome
        | CommandId::OpenSettings
        | CommandId::OpenAbout
        | CommandId::ThemeLight
        | CommandId::ThemeDark
        | CommandId::StartDemoTask
        | CommandId::CheckConnectivity => CommandAvailability {
            enabled: true,
            disabled_reason: None,
        },
        CommandId::OpenForm => feature_availability(cfg!(feature = "form"), "command_form"),
        CommandId::OpenNotifications => {
            feature_availability(cfg!(feature = "notifications"), "command_notifications")
        }
        CommandId::OpenDiagnostics => {
            feature_availability(cfg!(feature = "diagnostics"), "command_diagnostics")
        }
        CommandId::OpenSystemControls => {
            feature_availability(cfg!(feature = "system-controls"), "command_system_controls")
        }
        CommandId::StartTour => {
            feature_availability(cfg!(feature = "tutorial"), "tutorial_command")
        }
        CommandId::SignIn => feature_availability(cfg!(feature = "sign-in"), "command_sign_in"),
        CommandId::OpenDesktopWidgets => {
            feature_availability(cfg!(feature = "desktop-widgets"), "command_desktop_widgets")
        }
        CommandId::CopyDiagnostics => {
            let desktop = crate::desktop_actions::snapshot(cx);
            CommandAvailability {
                enabled: desktop.clipboard_available,
                disabled_reason: disabled_reason(
                    "command_reason_clipboard_unavailable",
                    !desktop.clipboard_available,
                ),
            }
        }
        CommandId::OpenLogsFolder | CommandId::OpenConfigFolder => {
            let desktop = crate::desktop_actions::snapshot(cx);
            CommandAvailability {
                enabled: desktop.opener_available,
                disabled_reason: disabled_reason(
                    "command_reason_opener_unavailable",
                    !desktop.opener_available,
                ),
            }
        }
        CommandId::Undo => {
            let undo = crate::undo_stack::can_undo(cx);
            CommandAvailability {
                enabled: undo.is_some(),
                disabled_reason: disabled_reason("command_reason_no_undo", undo.is_none()),
            }
        }
        CommandId::Redo => {
            let redo = crate::undo_stack::can_redo(cx);
            CommandAvailability {
                enabled: redo.is_some(),
                disabled_reason: disabled_reason("command_reason_no_redo", redo.is_none()),
            }
        }
        CommandId::Restart => CommandAvailability {
            enabled: cfg!(any(unix, windows)),
            disabled_reason: disabled_reason(
                "command_reason_restart_unavailable",
                !cfg!(any(unix, windows)),
            ),
        },
        CommandId::OpenMenubarCharts => CommandAvailability {
            enabled: MENUBAR_CHARTS_AVAILABLE,
            disabled_reason: disabled_reason(
                "command_reason_menubar_charts_unavailable",
                !MENUBAR_CHARTS_AVAILABLE,
            ),
        },
        CommandId::SignOut => {
            #[cfg(feature = "auth-core")]
            {
                let signed_in = matches!(
                    crate::auth_ui::snapshot(cx).state,
                    gpui_auth::AuthState::SignedIn { .. }
                );
                CommandAvailability {
                    enabled: signed_in,
                    disabled_reason: disabled_reason("command_reason_signed_out", !signed_in),
                }
            }
            #[cfg(not(feature = "auth-core"))]
            {
                feature_availability(false, "command_reason_signed_out")
            }
        }
    }
}

pub const REGISTRY: &[CommandSpec] = &[
    command(
        CommandId::OpenHome,
        "command_home",
        "command_home_subtitle",
        IconName::Inbox,
    ),
    command(
        CommandId::OpenForm,
        "command_form",
        "command_form_subtitle",
        IconName::File,
    ),
    command(
        CommandId::OpenSettings,
        "command_settings",
        "command_settings_subtitle",
        IconName::Settings2,
    ),
    command(
        CommandId::OpenNotifications,
        "command_notifications",
        "command_notifications_subtitle",
        IconName::Bell,
    ),
    command(
        CommandId::OpenDiagnostics,
        "command_diagnostics",
        "command_diagnostics_subtitle",
        IconName::Info,
    ),
    command(
        CommandId::OpenAbout,
        "command_about",
        "command_about_subtitle",
        IconName::Info,
    ),
    command(
        CommandId::OpenSystemControls,
        "command_system_controls",
        "command_system_controls_subtitle",
        IconName::Settings2,
    ),
    command(
        CommandId::ThemeLight,
        "command_light_mode",
        "command_light_mode_subtitle",
        IconName::Sun,
    ),
    command(
        CommandId::ThemeDark,
        "command_dark_mode",
        "command_dark_mode_subtitle",
        IconName::Moon,
    ),
    command(
        CommandId::StartDemoTask,
        "command_start_demo_task",
        "command_start_demo_task_subtitle",
        IconName::Play,
    ),
    command(
        CommandId::CheckConnectivity,
        "command_check_connectivity",
        "command_check_connectivity_subtitle",
        IconName::Globe,
    ),
    command(
        CommandId::CopyDiagnostics,
        "command_copy_diagnostics",
        "command_copy_diagnostics_subtitle",
        IconName::Info,
    ),
    command(
        CommandId::OpenLogsFolder,
        "command_open_logs_folder",
        "command_open_logs_folder_subtitle",
        IconName::Info,
    ),
    command(
        CommandId::OpenConfigFolder,
        "command_open_config_folder",
        "command_open_config_folder_subtitle",
        IconName::Info,
    ),
    command(
        CommandId::Undo,
        "command_undo",
        "command_undo_subtitle",
        IconName::Info,
    ),
    command(
        CommandId::Redo,
        "command_redo",
        "command_redo_subtitle",
        IconName::Info,
    ),
    command(
        CommandId::Restart,
        "command_restart",
        "command_restart_subtitle",
        IconName::Info,
    ),
    command(
        CommandId::OpenMenubarCharts,
        "command_menubar_charts",
        "command_menubar_charts_subtitle",
        IconName::ChartPie,
    ),
    command(
        CommandId::StartTour,
        "tutorial_command",
        "tutorial_command_subtitle",
        IconName::Map,
    ),
    command(
        CommandId::SignIn,
        "command_sign_in",
        "command_sign_in_subtitle",
        IconName::User,
    ),
    command(
        CommandId::SignOut,
        "command_sign_out",
        "command_sign_out_subtitle",
        IconName::CircleUser,
    ),
    command(
        CommandId::OpenDesktopWidgets,
        "command_desktop_widgets",
        "command_desktop_widgets_subtitle",
        IconName::PanelBottom,
    ),
];

pub fn spec(id: CommandId) -> Option<&'static CommandSpec> {
    REGISTRY.iter().find(|spec| spec.id == id)
}

pub fn execute(id: CommandId, cx: &mut App) {
    let availability = availability(id, cx);
    if !availability.enabled {
        tracing::warn!(
            target: "gpui_starter::commands",
            command = ?id,
            reason = ?availability.disabled_reason,
            "command ignored"
        );
        return;
    }
    match id {
        CommandId::OpenHome => navigate(Page::Home, cx),
        CommandId::OpenForm => navigate(Page::Form, cx),
        CommandId::OpenSettings => navigate(Page::Settings, cx),
        CommandId::OpenNotifications => navigate(Page::Notifications, cx),
        CommandId::OpenDiagnostics => navigate(Page::Diagnostics, cx),
        CommandId::OpenAbout => navigate(Page::About, cx),
        CommandId::OpenSystemControls => navigate(Page::SystemControls, cx),
        CommandId::ThemeLight => crate::services::theme::set_theme_mode(ThemeMode::Light, cx),
        CommandId::ThemeDark => crate::services::theme::set_theme_mode(ThemeMode::Dark, cx),
        CommandId::StartDemoTask => crate::tasks::start_demo_task(cx),
        CommandId::CheckConnectivity => crate::connectivity::check_now(cx),
        CommandId::CopyDiagnostics => {
            if let Err(error) = crate::desktop_actions::copy_diagnostics(cx) {
                tracing::warn!(target: "gpui_starter::commands", %error, "copy diagnostics failed");
            }
        }
        CommandId::OpenLogsFolder => {
            if let Err(error) = crate::desktop_actions::open_logs_folder(cx) {
                tracing::warn!(target: "gpui_starter::commands", %error, "open logs folder failed");
            }
        }
        CommandId::OpenConfigFolder => {
            if let Err(error) = crate::desktop_actions::open_config_folder(cx) {
                tracing::warn!(target: "gpui_starter::commands", %error, "open config folder failed");
            }
        }
        CommandId::Undo => {
            let _ = crate::undo_stack::undo(cx);
        }
        CommandId::Redo => {
            let _ = crate::undo_stack::redo(cx);
        }
        CommandId::Restart => {
            #[cfg(any(unix, windows))]
            cx.dispatch_action(&crate::services::actions::Restart);
        }
        CommandId::OpenMenubarCharts | CommandId::StartTour => run_handler(id, cx),
        CommandId::SignIn => navigate(Page::SignIn, cx),
        CommandId::OpenDesktopWidgets => navigate(Page::DesktopWidgets, cx),
        CommandId::SignOut =>
        {
            #[cfg(feature = "auth-core")]
            match crate::services::auth::controller(cx) {
                Some(entity) => {
                    entity.update(cx, |controller, cx| controller.sign_out(cx));
                }
                None => {
                    tracing::warn!(
                        target: "gpui_starter::commands",
                        "sign-out requested without an auth controller"
                    );
                }
            }
        }
    }
}

fn navigate(page: Page, cx: &mut App) {
    events::emit(AppEventKind::Navigate(AppRoute::page(page)), cx);
}

const fn command(
    id: CommandId,
    title_key: &'static str,
    subtitle_key: &'static str,
    icon: IconName,
) -> CommandSpec {
    CommandSpec {
        id,
        title_key,
        subtitle_key,
        icon,
    }
}

fn feature_availability(enabled: bool, reason_key: &'static str) -> CommandAvailability {
    CommandAvailability {
        enabled,
        disabled_reason: disabled_reason(reason_key, !enabled),
    }
}

fn disabled_reason(key: &str, disabled: bool) -> Option<SharedString> {
    disabled.then(|| crate::i18n::localize(key).into())
}

#[cfg(test)]
#[path = "commands.test.rs"]
mod commands_test;
