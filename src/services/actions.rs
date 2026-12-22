use gpui_kit::actions;
use gpui_kit::component::ThemeMode;
use gpui_kit::{Action, App, SharedString};

use crate::runtime::root_window::root_window;

actions!(
    app,
    [
        About,
        Quit,
        ToggleSearch,
        OpenDiagnostics,
        TriggerTestPanic,
        Restart
    ]
);

#[derive(Action, Clone, PartialEq, Eq, serde::Deserialize)]
#[action(namespace = app, no_json)]
pub struct SelectLocale(pub SharedString);

#[derive(Action, Clone, PartialEq, Eq, serde::Deserialize)]
#[action(namespace = app, no_json)]
pub struct SelectFont(pub usize);

#[derive(Action, Clone, PartialEq, Eq, serde::Deserialize)]
#[action(namespace = app, no_json)]
pub struct SelectRadius(pub usize);

#[derive(Action, Clone, PartialEq, Eq, serde::Deserialize)]
#[action(namespace = app, no_json)]
pub struct ExecuteCommand(pub crate::commands::CommandId);

#[derive(Action, Clone, PartialEq, Eq, serde::Deserialize)]
#[action(namespace = app, no_json)]
pub struct SwitchTheme(pub SharedString);

#[derive(Action, Clone, PartialEq, Eq, serde::Deserialize)]
#[action(namespace = app, no_json)]
pub struct SwitchThemeMode(pub ThemeMode);

// why: App::dispatch_action routes at active_window(), which still reports a closing palette.
pub fn dispatch_quit(cx: &mut App) {
    let routed = root_window(cx).is_some_and(|root| {
        root.update(cx, |_, window, cx| {
            window.dispatch_action(Box::new(Quit), cx)
        })
        .is_ok()
    });
    if !routed {
        cx.dispatch_action(&Quit);
    }
}
