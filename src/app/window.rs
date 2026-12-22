use gpui_kit::component::TitleBar;
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, DisplayId, Focusable as _, QuitMode,
    SharedString, Size, WindowBounds, WindowId, WindowKind, WindowOptions, point, px, size,
};

use crate::runtime::root_window::{RootWindow, root_window};

fn note_root_window(handle: AnyWindowHandle, cx: &mut App) {
    cx.set_global(RootWindow(handle));
}

pub fn install_close_tracker(cx: &mut App) {
    // why: off macOS gpui quits when the last window closes, floats included.
    cx.set_quit_mode(QuitMode::Explicit);
    cx.on_window_closed(|cx, window_id| forget_root_window(window_id, cx))
        .detach();
}

// why: remove_global panics on a missing global.
fn forget_root_window(window_id: WindowId, cx: &mut App) {
    let Some(root) = root_window(cx) else {
        return;
    };
    if root.window_id() != window_id {
        return;
    }
    cx.remove_global::<RootWindow>();
    #[cfg(not(target_os = "macos"))]
    if cx.windows().is_empty() {
        cx.dispatch_action(&crate::services::actions::Quit);
    }
}

fn should_close_root_window(cx: &App) -> bool {
    if cfg!(target_os = "macos") {
        cx.hide();
        return false;
    }
    true
}

fn restored_bounds(
    persisted: &crate::app_state::PersistedWindowBounds,
    cx: &App,
) -> (WindowBounds, Option<DisplayId>) {
    let restored_size = size(
        px(persisted.width.max(480.0)),
        px(persisted.height.max(320.0)),
    );
    let display = persisted.display_id.as_deref().and_then(|wanted| {
        cx.displays().into_iter().find(|display| {
            display
                .uuid()
                .ok()
                .is_some_and(|uuid| uuid.to_string() == wanted)
        })
    });
    let at = point(px(persisted.x), px(persisted.y));
    let bounds = match &display {
        Some(display) if !cfg!(target_os = "linux") && display.bounds().contains(&at) => {
            Bounds::new(at, restored_size)
        }
        _ => Bounds::centered(
            display.as_ref().map(|display| display.id()),
            restored_size,
            cx,
        ),
    };
    let window_bounds = match persisted.state {
        crate::app_state::PersistedWindowState::Windowed => WindowBounds::Windowed(bounds),
        crate::app_state::PersistedWindowState::Maximized => WindowBounds::Maximized(bounds),
        crate::app_state::PersistedWindowState::Fullscreen => WindowBounds::Fullscreen(bounds),
    };
    (window_bounds, display.map(|display| display.id()))
}

pub fn create_new_window(title: &str, cx: &mut App) {
    let mut window_size = size(px(1400.0), px(900.0));
    if let Some(display) = cx.primary_display() {
        let display_size = display.bounds().size;
        window_size.width = window_size.width.min(display_size.width * 0.85);
        window_size.height = window_size.height.min(display_size.height * 0.85);
    }
    let (window_bounds, display_id) = match crate::app_state::config(cx).window_bounds.as_ref() {
        Some(persisted) => restored_bounds(persisted, cx),
        None => (
            WindowBounds::Windowed(Bounds::centered(None, window_size, cx)),
            None,
        ),
    };
    let title: SharedString = title.into();

    cx.spawn(async move |cx| {
        let options = WindowOptions {
            window_bounds: Some(window_bounds),
            display_id,
            titlebar: Some(TitleBar::title_bar_options()),
            window_min_size: Some(Size {
                width: px(480.),
                height: px(320.),
            }),
            kind: WindowKind::Normal,
            // why: the app id becomes Wayland app_id / X11 WM_CLASS and must match the .desktop StartupWMClass.
            app_id: Some("gpui-starter".to_string()),
            #[cfg(target_os = "linux")]
            window_background: gpui_kit::WindowBackgroundAppearance::Transparent,
            #[cfg(target_os = "linux")]
            window_decorations: Some(gpui_kit::WindowDecorations::Client),
            #[cfg(target_os = "linux")]
            icon: crate::platform::assets::window_icon(),
            ..Default::default()
        };

        let root_title = title.clone();
        let opened = cx.update(|cx| {
            gpui_kit::open_window(options, cx, move |window, cx| {
                window.on_window_should_close(cx, |_, cx| should_close_root_window(cx));
                let root_view = cx.new(|cx| crate::root::AppRoot::new(root_title, window, cx));

                let focus_handle = root_view.focus_handle(cx);
                window.defer(cx, move |window, cx| {
                    focus_handle.focus(window, cx);
                });

                root_view
            })
        });
        let Ok((window, _root_view)) = opened.await else {
            tracing::error!("failed to open window");
            return Ok::<_, anyhow::Error>(());
        };

        cx.update(|cx| note_root_window(window, cx));

        window.update(cx, |_, window, _| {
            window.activate_window();
            window.set_window_title(&title);
        })?;
        cx.update(crate::accessibility::refresh);

        Ok::<_, anyhow::Error>(())
    })
    .detach();
}

#[cfg(test)]
#[path = "window.test.rs"]
mod window_test;
