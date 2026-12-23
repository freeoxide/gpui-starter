use crossbeam_channel::Select;
use gpui_kit::App;
use tray_icon::{
    MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
};

use super::LOG;
use crate::platform::assets;

#[cfg(test)]
#[path = "windows.test.rs"]
mod windows_test;

// why: tray-icon exposes no dimensions query, so the 16x16 tray glyph size is fixed here.
const ICON_SIZE: usize = 16;

fn branded_icon() -> Result<tray_icon::Icon, String> {
    let png = assets::app_icon_png(ICON_SIZE as u16)
        .ok_or_else(|| format!("no {ICON_SIZE}px PNG in the embedded hicolor set"))?;
    let (width, height) = (png.width(), png.height());
    tray_icon::Icon::from_rgba(png.into_raw(), width, height)
        .map_err(|err| format!("embedded {ICON_SIZE}px tray PNG rejected: {err}"))
}

const SHOW_MENU_ID: &str = "gpui-starter-show";
const CHARTS_MENU_ID: &str = "gpui-starter-charts";
const SETTINGS_MENU_ID: &str = "gpui-starter-settings";
const QUIT_MENU_ID: &str = "gpui-starter-quit";

enum MenuItemSpec {
    Action { id: &'static str, label: String },
    Separator,
}

fn menu_items() -> Vec<MenuItemSpec> {
    vec![
        MenuItemSpec::Action {
            id: SHOW_MENU_ID,
            label: crate::i18n::localize("tray_show_window"),
        },
        MenuItemSpec::Action {
            id: CHARTS_MENU_ID,
            label: crate::i18n::localize("menubar_charts_tray_menu"),
        },
        MenuItemSpec::Action {
            id: SETTINGS_MENU_ID,
            label: crate::i18n::localize("tray_open_settings"),
        },
        MenuItemSpec::Separator,
        MenuItemSpec::Action {
            id: QUIT_MENU_ID,
            label: crate::i18n::localize("tray_quit"),
        },
    ]
}

fn build_menu() -> tray_icon::menu::Result<Menu> {
    let menu = Menu::new();
    for spec in menu_items() {
        match spec {
            MenuItemSpec::Action { id, label } => {
                menu.append(&MenuItem::with_id(id, label, true, None))?;
            }
            MenuItemSpec::Separator => menu.append(&PredefinedMenuItem::separator())?,
        }
    }
    Ok(menu)
}

pub(super) enum TrayAction {
    OpenLauncher,
    ShowWindow,
    OpenCharts,
    OpenSettings,
    Quit,
}

fn action_for_menu_id(id: &str) -> Option<TrayAction> {
    match id {
        SHOW_MENU_ID => Some(TrayAction::ShowWindow),
        CHARTS_MENU_ID => Some(TrayAction::OpenCharts),
        SETTINGS_MENU_ID => Some(TrayAction::OpenSettings),
        QUIT_MENU_ID => Some(TrayAction::Quit),
        _ => None,
    }
}

fn action_from_tray_event(event: &TrayIconEvent) -> Option<TrayAction> {
    if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
    } = event
    {
        tracing::info!(target: LOG, source = "tray_click", "Launcher trigger");
        return Some(TrayAction::OpenLauncher);
    }
    None
}

fn action_from_menu_event(event: &MenuEvent) -> Option<TrayAction> {
    let action = action_for_menu_id(event.id().as_ref());
    if action.is_some() {
        tracing::info!(
            target: LOG,
            source = "tray_menu",
            id = %event.id().as_ref(),
            "Tray menu action"
        );
    }
    action
}

fn show_window(cx: &mut App) {
    let Some(handle) = crate::runtime::root_window::root_window(cx) else {
        tracing::warn!(target: LOG, "no root window recorded; tray show ignored");
        return;
    };
    if let Err(err) = handle.update(cx, |_, window, _| window.activate_window()) {
        tracing::warn!(target: LOG, error = %err, "failed to activate root window from tray");
    }
}

pub(super) fn apply_action(action: TrayAction, cx: &mut App) {
    match action {
        TrayAction::OpenLauncher => crate::features::command_palette::open_launcher(cx),
        TrayAction::ShowWindow => show_window(cx),
        TrayAction::OpenCharts => {
            #[cfg(feature = "menubar-charts")]
            crate::features::menubar_charts::open_sheet(cx);
        }
        TrayAction::OpenSettings => crate::events::emit(
            crate::events::AppEventKind::Navigate(crate::routes::AppRoute::page(
                crate::page::Page::Settings,
            )),
            cx,
        ),
        // why: dispatching mid-update hits active-window resolution, which fails during teardown on Windows.
        TrayAction::Quit => cx.defer(crate::services::actions::dispatch_quit),
    }
}

pub(super) fn build_tray() -> Result<tray_icon::TrayIcon, String> {
    let menu = build_menu().map_err(|err| format!("tray menu build failed: {err}"))?;
    let icon = branded_icon()?;
    // why: tray-icon creates its hidden window on the main thread and rides the app's message pump.
    TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_icon(icon)
        .with_tooltip("GPUI Starter")
        .with_menu_on_left_click(false)
        .build()
        .map_err(|err| err.to_string())
}

pub(super) fn spawn_event_drain(tx: flume::Sender<TrayAction>) -> Result<(), String> {
    std::thread::Builder::new()
        .name("gpui-tray-events".into())
        .spawn(move || {
            let tray_rx = TrayIconEvent::receiver();
            let menu_rx = MenuEvent::receiver();
            let mut select = Select::new();
            let tray_op = select.recv(tray_rx);
            let menu_op = select.recv(menu_rx);
            loop {
                let oper = select.select();
                let action = if oper.index() == tray_op {
                    match oper.recv(tray_rx) {
                        Ok(event) => action_from_tray_event(&event),
                        Err(_) => return,
                    }
                } else if oper.index() == menu_op {
                    match oper.recv(menu_rx) {
                        Ok(event) => action_from_menu_event(&event),
                        Err(_) => return,
                    }
                } else {
                    unreachable!("unknown select operation index")
                };
                if let Some(action) = action {
                    let _ = tx.send(action);
                }
            }
        })
        .map(|_| ())
        .map_err(|err| format!("failed to spawn gpui-tray-events thread: {err}"))
}
