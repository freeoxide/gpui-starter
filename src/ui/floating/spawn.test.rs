use std::rc::Rc;

use gpui_kit::{
    AnyView, AnyWindowHandle, App, Bounds, Context, IntoElement, Modifiers, ParentElement as _,
    Point, Render, Styled as _, TestAppContext, VisualTestContext, Window, div, point, px, size,
};

use super::*;
use crate::app::window::{RootWindow, install_close_tracker, root_window};
use crate::ui::floating::{FloatSurface, LayerShellSpec, Placement9, init, is_open};

struct Blank;

impl Render for Blank {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

fn blank_view(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Blank).into()
}

/// Lets a spawn's window open and returns it. A native float hands back its
/// id until the open task resolves; one that opens no window fails here.
fn opened_window(handle: &FloatingHandle, cx: &mut TestAppContext) -> AnyWindowHandle {
    cx.run_until_parked();
    cx.read(|cx| handle.native_window(cx))
        .expect("the float opens a native window")
}

fn float_bounds() -> Bounds<Pixels> {
    Bounds {
        origin: point(px(0.), px(0.)),
        size: size(px(120.), px(90.)),
    }
}

#[test]
fn float_window_options_carry_no_native_chrome() {
    let spec = FloatingSpec::new(FloatingWindowId("chrome".into()), float_bounds().size);
    let options = float_window_options(&spec, float_bounds());
    assert!(
        options.titlebar.is_none(),
        "a titlebar option set adds traffic lights or a WM caption"
    );
    assert!(!options.is_minimizable);
    assert!(options.is_movable, "the header drag surface needs it");
    assert_eq!(options.kind, WindowKind::Floating);
    assert_eq!(options.is_resizable, spec.is_resizable());
    #[cfg(target_os = "linux")]
    assert_eq!(
        options.window_decorations,
        Some(gpui_kit::WindowDecorations::Client),
        "server decorations would draw a WM titlebar with window buttons"
    );

    let pinned = float_window_options(
        &FloatingSpec::new(FloatingWindowId("pinned".into()), float_bounds().size)
            .level(FloatLevel::AlwaysOnTop)
            .resizable(true),
        float_bounds(),
    );
    assert_eq!(pinned.kind, WindowKind::PopUp);
    assert!(!pinned.is_resizable, "always-on-top floats are fixed-size");
}

#[gpui_kit::test]
async fn a_spawn_registers_the_float_at_once_and_hands_it_its_window_later(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let id = FloatingWindowId("opening".into());
    let handle = cx
        .update(|cx| {
            spawn_floating(
                FloatingSpec::new(id.clone(), size(px(120.), px(90.))),
                blank_view,
                cx,
            )
        })
        .unwrap();
    assert!(
        cx.read(|cx| is_open(&id, cx)),
        "the float registers before its window opens"
    );
    assert!(
        cx.read(|cx| handle.native_window(cx)).is_none(),
        "nothing has run the open yet"
    );
    assert!(matches!(
        cx.read(floating_snapshot)[0].handle,
        FloatingHandle::Overlay(_)
    ));

    let window = opened_window(&handle, cx);
    let FloatingHandle::Native(registered) = cx.read(floating_snapshot)[0].handle.clone() else {
        panic!("the registered float carries its window");
    };
    assert_eq!(registered.window_id(), window.window_id());
    assert_eq!(
        cx.read(|cx| handle.native_window(cx).map(|window| window.window_id())),
        Some(window.window_id()),
        "the handle a spawn returns reaches the window once it is open"
    );
}

#[gpui_kit::test]
async fn closing_a_float_while_its_window_opens_cancels_it(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let handle = cx
        .update(|cx| {
            spawn_floating(
                FloatingSpec::new(
                    FloatingWindowId("cancelled".into()),
                    size(px(120.), px(90.)),
                ),
                blank_view,
                cx,
            )
        })
        .unwrap();
    assert!(cx.update(|cx| close_floating(&handle, cx)));

    cx.run_until_parked();
    assert!(cx.read(floating_snapshot).is_empty());
    assert_eq!(
        cx.read(|cx| cx.windows().len()),
        0,
        "the window that was opening must close when it lands"
    );
}

#[gpui_kit::test]
async fn the_handle_a_spawn_returns_keeps_working_once_the_window_is_open(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let handle = cx
        .update(|cx| {
            spawn_floating(
                FloatingSpec::new(FloatingWindowId("by-id".into()), size(px(120.), px(90.))),
                blank_view,
                cx,
            )
        })
        .unwrap();
    let window = opened_window(&handle, cx);

    assert!(cx.update(|cx| close_floating(&handle, cx)));
    assert!(cx.read(floating_snapshot).is_empty());
    assert!(
        !cx.read(|cx| cx.windows().contains(&window)),
        "closing by the spawn handle removes the window, not only its entry"
    );
}

#[gpui_kit::test]
async fn respawning_a_float_while_its_window_opens_keeps_one_window(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let id = FloatingWindowId("respawn-opening".into());
    cx.update(|cx| {
        spawn_floating(
            FloatingSpec::new(id.clone(), size(px(120.), px(90.))),
            blank_view,
            cx,
        )
    })
    .unwrap();

    assert!(cx.update(|cx| respawn_floating(&id, cx)));
    cx.run_until_parked();
    let snapshot = cx.read(floating_snapshot);
    assert_eq!(snapshot.len(), 1, "respawn must not duplicate the entry");
    assert!(matches!(snapshot[0].handle, FloatingHandle::Native(_)));
    assert_eq!(
        cx.read(|cx| cx.windows().len()),
        1,
        "the window the first spawn was opening must close when it lands"
    );
}

#[gpui_kit::test]
async fn a_spawned_float_still_carries_a_window_title_without_chrome(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let handle = cx
        .update(|cx| {
            spawn_floating(
                FloatingSpec::new(FloatingWindowId("titled".into()), size(px(120.), px(90.)))
                    .title("Weather"),
                blank_view,
                cx,
            )
        })
        .unwrap();
    let mut cx = VisualTestContext::from_window(opened_window(&handle, cx), cx);
    assert_eq!(cx.window_title().as_deref(), Some("Weather"));
}

#[gpui_kit::test]
async fn escape_dismisses_a_spawned_float_with_no_click_first(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let handle = cx
        .update(|cx| {
            spawn_floating(
                FloatingSpec::new(FloatingWindowId("esc".into()), size(px(200.), px(120.))),
                blank_view,
                cx,
            )
        })
        .unwrap();
    let mut cx = VisualTestContext::from_window(opened_window(&handle, cx), cx);
    cx.simulate_keystrokes("escape");
    assert!(
        cx.read(floating_snapshot).is_empty(),
        "Esc must dismiss straight from open: the float owns its keyboard from birth"
    );
}

#[gpui_kit::test]
async fn spawns_a_screen_centered_native_float(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let handle = cx
        .update(|cx| {
            spawn_floating(
                FloatingSpec::new(
                    FloatingWindowId("screen-center".into()),
                    size(px(200.), px(120.)),
                ),
                blank_view,
                cx,
            )
        })
        .unwrap();
    let _ = opened_window(&handle, cx);
    let snapshot = cx.read(floating_snapshot);
    assert_eq!(snapshot.len(), 1);
    assert_eq!(snapshot[0].id.0, "screen-center");
    assert_eq!(snapshot[0].title, "screen-center");
    assert_eq!(
        snapshot[0].bounds,
        Bounds {
            origin: point(px(860.), px(480.)),
            size: size(px(200.), px(120.)),
        }
    );
    assert_eq!(snapshot[0].surface, FloatSurface::Window);
}

#[gpui_kit::test]
async fn spawns_a_window_anchored_float_at_the_anchor_placement(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let window = cx.open_window(size(px(800.), px(600.)), |_, _| Blank);
    let handle = cx
        .update(|cx| {
            spawn_floating(
                FloatingSpec::new(FloatingWindowId("anchored".into()), size(px(100.), px(80.)))
                    .anchor(FloatAnchor::Window {
                        window: window.into(),
                        placement: Placement9::TopRight,
                        offset: point(px(8.), px(8.)),
                    }),
                blank_view,
                cx,
            )
        })
        .unwrap();
    let _ = opened_window(&handle, cx);
    let snapshot = cx.read(floating_snapshot);
    assert_eq!(snapshot.len(), 1);
    assert_eq!(snapshot[0].bounds.origin, point(px(708.), px(8.)));
}

#[gpui_kit::test]
async fn a_window_anchored_float_spawned_from_a_click_inside_the_anchor_window_opens(
    cx: &mut TestAppContext,
) {
    struct SpawnHost;
    impl Render for SpawnHost {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(
                gpui_kit::component::button::Button::new("spawn-float")
                    .label("Spawn float")
                    .on_click(cx.listener(|_, _, window, cx| {
                        // The anchor window is mid-dispatch here: its update
                        // lease is held, the field failure mode.
                        let spec = FloatingSpec::new(
                            FloatingWindowId("click-anchored".into()),
                            size(px(100.), px(80.)),
                        )
                        .anchor(FloatAnchor::Window {
                            window: window.window_handle(),
                            placement: Placement9::TopRight,
                            offset: point(px(8.), px(8.)),
                        });
                        let spawned = spawn_floating(spec, blank_view, cx);
                        assert!(
                            spawned.is_ok(),
                            "a mid-dispatch spawn must not report failure"
                        );
                    })),
            )
        }
    }

    cx.update(gpui_kit::init);
    cx.update(init);
    let window = cx.open_window(size(px(800.), px(600.)), |_, _| SpawnHost);
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    cx.simulate_click(point(px(30.), px(12.)), Modifiers::none());
    cx.run_until_parked();
    let snapshot = cx.read(floating_snapshot);
    assert_eq!(snapshot.len(), 1, "the deferred open must settle");
    assert_eq!(snapshot[0].id.0, "click-anchored");
    assert!(matches!(snapshot[0].handle, FloatingHandle::Native(_)));
    assert_eq!(
        snapshot[0].bounds.origin,
        point(px(708.), px(8.)),
        "bounds must match the settled-dispatch anchor, not a fallback"
    );
}

#[gpui_kit::test]
async fn a_mid_dispatch_window_anchor_defers_until_the_cycle_settles(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let window = cx.open_window(size(px(800.), px(600.)), |_, _| Blank);
    let anchor: AnyWindowHandle = window.into();
    let mid_dispatch_empty = std::cell::Cell::new(false);
    let interim = cx.update(|cx| {
        let probe = &mid_dispatch_empty;
        anchor.update(cx, move |_, _, cx| {
            let spawned = spawn_floating(
                FloatingSpec::new(FloatingWindowId("deferred".into()), size(px(120.), px(90.)))
                    .anchor(FloatAnchor::Window {
                        window: anchor,
                        placement: Placement9::Center,
                        offset: Point::default(),
                    }),
                blank_view,
                cx,
            );
            probe.set(floating_snapshot(cx).is_empty());
            spawned
        })
    });
    let handle = interim
        .expect("the anchor window update itself must succeed")
        .expect("the mid-dispatch spawn returns an interim handle");
    assert!(
        matches!(handle, FloatingHandle::Overlay(_)),
        "the interim handle must be inert, not a window"
    );
    assert!(
        mid_dispatch_empty.get(),
        "no window may open before bounds resolve"
    );
    let settled = cx.read(floating_snapshot);
    assert_eq!(settled.len(), 1, "the effect flush completes the open");
    let _ = opened_window(&handle, cx);
    assert!(matches!(
        cx.read(floating_snapshot)[0].handle,
        FloatingHandle::Native(_)
    ));
    assert_eq!(
        settled[0].bounds.origin,
        point(px(340.), px(255.)),
        "800x600 anchor centered: 400-60, 300-45"
    );
}

#[gpui_kit::test]
async fn a_mid_dispatch_screen_anchor_spawn_does_not_defer(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let window = cx.open_window(size(px(800.), px(600.)), |_, _| Blank);
    let anchor: AnyWindowHandle = window.into();
    let handle = cx.update(|cx| {
        anchor.update(cx, |_, _, cx| {
            spawn_floating(
                FloatingSpec::new(
                    FloatingWindowId("screen-mid-dispatch".into()),
                    size(px(120.), px(90.)),
                )
                .anchor(FloatAnchor::Screen {
                    display: None,
                    placement: Placement9::Center,
                    offset: Point::default(),
                }),
                blank_view,
                cx,
            )
        })
    });
    let handle = handle
        .expect("the anchor window update itself must succeed")
        .expect("screen anchors resolve inside a dispatch");
    assert_eq!(
        cx.read(floating_snapshot).len(),
        1,
        "a screen anchor registers the float inside the dispatch, with no deferral"
    );
    let _ = opened_window(&handle, cx);
}

#[gpui_kit::test]
async fn a_stale_anchor_window_fails_the_spawn_without_opening_a_window(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let window = cx.open_window(size(px(800.), px(600.)), |_, _| Blank);
    let anchor: AnyWindowHandle = window.into();
    cx.update(|cx| {
        anchor
            .update(cx, |_, window, _| window.remove_window())
            .unwrap();
    });
    let result = cx.update(|cx| {
        spawn_floating(
            FloatingSpec::new(FloatingWindowId("stale".into()), size(px(120.), px(90.))).anchor(
                FloatAnchor::Window {
                    window: anchor,
                    placement: Placement9::Center,
                    offset: Point::default(),
                },
            ),
            blank_view,
            cx,
        )
    });
    let error = result.expect_err("a dead handle must not resolve");
    assert_eq!(error.to_string(), "floating anchor unavailable");
    assert!(
        cx.read(floating_snapshot).is_empty(),
        "no deferral and no window for a closed anchor"
    );
}

#[gpui_kit::test]
async fn a_screen_anchor_spawn_with_an_unknown_display_fails_without_deferring(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let result = cx.update(|cx| {
        spawn_floating(
            FloatingSpec::new(
                FloatingWindowId("stale-display".into()),
                size(px(120.), px(90.)),
            )
            .anchor(FloatAnchor::Screen {
                display: Some(gpui_kit::DisplayId::new(999)),
                placement: Placement9::Center,
                offset: Point::default(),
            }),
            blank_view,
            cx,
        )
    });
    let error = result.expect_err("a real Screen-anchor failure must surface, not defer");
    assert_eq!(error.to_string(), "floating anchor unavailable");
    assert!(
        cx.read(floating_snapshot).is_empty(),
        "no interim entry, no window, no retry for a display failure"
    );
}

#[gpui_kit::test]
async fn close_floating_closes_once_and_empties_the_registry(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    cx.open_window(size(px(400.), px(300.)), |_, _| Blank);
    let handle = cx
        .update(|cx| {
            spawn_floating(
                FloatingSpec::new(FloatingWindowId("closed".into()), size(px(120.), px(90.))),
                blank_view,
                cx,
            )
        })
        .unwrap();
    let first = cx.update(|cx| close_floating(&handle, cx));
    assert!(first);
    assert!(cx.read(floating_snapshot).is_empty());
    let second = cx.update(|cx| close_floating(&handle, cx));
    assert!(!second);
}

#[gpui_kit::test]
async fn close_all_floating_returns_the_prior_count_and_clears_the_registry(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    cx.update(init);
    cx.open_window(size(px(400.), px(300.)), |_, _| Blank);
    cx.update(|cx| {
        for id in ["one", "two", "three"] {
            spawn_floating(
                FloatingSpec::new(FloatingWindowId(id.into()), size(px(120.), px(90.))),
                blank_view,
                cx,
            )
            .unwrap();
        }
    });
    let closed = cx.update(close_all_floating);
    assert_eq!(closed, 3);
    assert!(cx.read(floating_snapshot).is_empty());
}

#[gpui_kit::test]
async fn respawn_floating_reopens_a_known_id_and_rejects_unknown_ones(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    cx.open_window(size(px(400.), px(300.)), |_, _| Blank);
    let id = FloatingWindowId("respawn".into());
    cx.update(|cx| {
        spawn_floating(
            FloatingSpec::new(id.clone(), size(px(120.), px(90.))),
            blank_view,
            cx,
        )
        .unwrap();
    });
    let respawned = cx.update(|cx| respawn_floating(&id, cx));
    assert!(respawned);
    let snapshot = cx.read(floating_snapshot);
    assert_eq!(snapshot.len(), 1, "respawn must not duplicate the entry");
    assert_eq!(snapshot[0].id.0, "respawn");
    let unknown = cx.update(|cx| respawn_floating(&FloatingWindowId("missing".into()), cx));
    assert!(!unknown);
}

#[gpui_kit::test]
async fn spawning_an_already_open_id_replaces_the_old_window(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let spawn = |cx: &mut App| {
        spawn_floating(
            FloatingSpec::new(
                FloatingWindowId("top-right".into()),
                size(px(120.), px(90.)),
            ),
            blank_view,
            cx,
        )
        .unwrap()
    };
    let first = cx.update(spawn);
    cx.update(spawn);
    let _ = opened_window(&first, cx);
    let snapshot = cx.read(floating_snapshot);
    assert_eq!(snapshot.len(), 1, "one id must mean one registry entry");
    assert!(matches!(snapshot[0].handle, FloatingHandle::Native(_)));
    assert_eq!(
        cx.read(|cx| cx.windows().len()),
        1,
        "the replaced spawn's window must close when its open lands, not linger"
    );
}

#[gpui_kit::test]
async fn window_close_tracker_removes_native_entries(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let handle = cx
        .update(|cx| {
            spawn_floating(
                FloatingSpec::new(FloatingWindowId("tracked".into()), size(px(120.), px(90.))),
                blank_view,
                cx,
            )
        })
        .unwrap();
    let window = opened_window(&handle, cx);
    cx.update(|cx| {
        window
            .update(cx, |_, window, _| window.remove_window())
            .unwrap();
    });
    assert!(cx.read(floating_snapshot).is_empty());
}

#[gpui_kit::test]
async fn spawning_with_click_through_succeeds_on_the_test_platform(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let handle = cx
        .update(|cx| {
            spawn_floating(
                FloatingSpec::new(
                    FloatingWindowId("pass-through".into()),
                    size(px(120.), px(90.)),
                )
                .click_through(true),
                blank_view,
                cx,
            )
        })
        .unwrap();
    let _ = opened_window(&handle, cx);
    let snapshot = cx.read(floating_snapshot);
    assert_eq!(snapshot.len(), 1);
    assert_eq!(snapshot[0].id.0, "pass-through");
}

#[gpui_kit::test]
async fn a_layer_shell_spec_degrades_to_a_native_window_float(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let handle = cx
        .update(|cx| {
            spawn_floating(
                FloatingSpec::new(FloatingWindowId("layered".into()), size(px(120.), px(90.)))
                    .layer_shell(LayerShellSpec::new()),
                blank_view,
                cx,
            )
        })
        .unwrap();
    let _ = opened_window(&handle, cx);
    let snapshot = cx.read(floating_snapshot);
    assert_eq!(snapshot.len(), 1);
    assert_eq!(snapshot[0].id.0, "layered");
    assert_eq!(snapshot[0].surface, FloatSurface::Window);
}

#[gpui_kit::test]
async fn runtime_toggles_return_false_on_the_test_platform(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let handle = cx
        .update(|cx| {
            spawn_floating(
                FloatingSpec::new(FloatingWindowId("toggled".into()), size(px(120.), px(90.))),
                blank_view,
                cx,
            )
        })
        .unwrap();
    // The toggles need an open window: a float still opening has none.
    let _ = opened_window(&handle, cx);
    let click_through = cx.update(|cx| set_floating_click_through(&handle, true, cx));
    assert!(!click_through);
    let topmost = cx.update(|cx| set_floating_always_on_top(&handle, true, cx));
    assert!(!topmost);
    let snapshot = cx.read(floating_snapshot);
    assert_eq!(snapshot[0].level, FloatLevel::Floating);
}

#[gpui_kit::test]
async fn runtime_toggles_return_false_for_overlay_handles(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let overlay = FloatingHandle::Overlay(FloatingWindowId("overlay".into()));
    cx.update(|cx| {
        set_entry(
            RegistryEntry {
                spec: FloatingSpec::new(
                    FloatingWindowId("overlay".into()),
                    size(px(120.), px(90.)),
                ),
                bounds: Bounds {
                    origin: point(px(0.), px(0.)),
                    size: size(px(120.), px(90.)),
                },
                handle: overlay.clone(),
                build: Rc::new(|_, cx: &mut App| -> AnyView { cx.new(|_| Blank).into() }),
                view: None,
                surface: FloatSurface::Window,
            },
            cx,
        );
    });
    assert!(!cx.update(|cx| set_floating_click_through(&overlay, true, cx)));
    assert!(!cx.update(|cx| set_floating_always_on_top(&overlay, true, cx)));
}

#[gpui_kit::test]
async fn topmost_toggle_tolerates_a_closed_native_handle(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let handle = cx
        .update(|cx| {
            spawn_floating(
                FloatingSpec::new(FloatingWindowId("gone".into()), size(px(120.), px(90.))),
                blank_view,
                cx,
            )
        })
        .unwrap();
    cx.update(|cx| close_floating(&handle, cx));
    assert!(!cx.update(|cx| set_floating_always_on_top(&handle, true, cx)));
    assert!(!cx.update(|cx| set_floating_click_through(&handle, true, cx)));
}

#[gpui_kit::test]
async fn an_independent_float_spawns_with_no_main_window_ever_opened(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let handle = cx
        .update(|cx| {
            spawn_screen_floating(
                FloatingSpec::new(FloatingWindowId("free".into()), size(px(160.), px(100.))),
                blank_view,
                cx,
            )
        })
        .unwrap();
    let _ = opened_window(&handle, cx);
    assert!(
        cx.read(root_window).is_none(),
        "the spawn path must never consult the root-window global"
    );
    assert_eq!(cx.read(floating_snapshot).len(), 1);
}

#[gpui_kit::test]
async fn screen_floats_outlive_the_main_window_and_spawn_after_its_close(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    cx.update(install_close_tracker);
    let main = cx.open_window(size(px(800.), px(600.)), |_, _| Blank);
    cx.update(|cx| cx.set_global(RootWindow(main.into())));
    let handle = cx
        .update(|cx| {
            spawn_screen_floating(
                FloatingSpec::new(
                    FloatingWindowId("survivor".into()),
                    size(px(160.), px(100.)),
                ),
                blank_view,
                cx,
            )
        })
        .unwrap();
    let float_window = opened_window(&handle, cx);
    cx.update(|cx| {
        main.update(cx, |_, window, _| window.remove_window())
            .unwrap();
    });
    assert!(
        cx.read(root_window).is_none(),
        "the root record must die with the window"
    );
    let snapshot = cx.read(floating_snapshot);
    assert_eq!(snapshot.len(), 1, "closing the root must not orphan floats");
    assert_eq!(snapshot[0].id.0, "survivor");
    assert!(
        cx.read(|cx| cx.windows().contains(&float_window)),
        "closing the root must not close floats"
    );
    let after = cx
        .update(|cx| {
            spawn_screen_floating(
                FloatingSpec::new(
                    FloatingWindowId("after-close".into()),
                    size(px(120.), px(90.)),
                ),
                blank_view,
                cx,
            )
        })
        .unwrap();
    let _ = opened_window(&after, cx);
}

#[gpui_kit::test]
async fn spawn_screen_floating_rejects_a_window_anchor(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    let window = cx.open_window(size(px(800.), px(600.)), |_, _| Blank);
    let result = cx.update(|cx| {
        spawn_screen_floating(
            FloatingSpec::new(
                FloatingWindowId("dependent".into()),
                size(px(120.), px(90.)),
            )
            .anchor(FloatAnchor::Window {
                window: window.into(),
                placement: Placement9::Center,
                offset: Point::default(),
            }),
            blank_view,
            cx,
        )
    });
    let error = result.expect_err("a window anchor depends on another window by definition");
    assert_eq!(
        error.to_string(),
        "independent floats require a Screen anchor"
    );
    assert!(
        cx.read(floating_snapshot).is_empty(),
        "a rejected independent spawn must open nothing"
    );
}

#[gpui_kit::test]
async fn a_screen_anchored_float_clamps_to_the_display_not_the_main_window(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    cx.update(init);
    cx.open_window(size(px(800.), px(600.)), |_, _| Blank);
    let clamped = cx
        .update(|cx| {
            spawn_screen_floating(
                FloatingSpec::new(
                    FloatingWindowId("off-window".into()),
                    size(px(120.), px(90.)),
                )
                .anchor(FloatAnchor::Screen {
                    display: None,
                    placement: Placement9::TopLeft,
                    offset: point(px(1500.), px(900.)),
                }),
                blank_view,
                cx,
            )
        })
        .unwrap();
    let snapshot = cx.read(floating_snapshot);
    assert_eq!(
        snapshot[0].bounds.origin,
        point(px(1500.), px(900.)),
        "inside the 1920x1080 display but outside the 800x600 main window"
    );
    let past_display = cx
        .update(|cx| {
            spawn_screen_floating(
                FloatingSpec::new(
                    FloatingWindowId("past-display".into()),
                    size(px(120.), px(90.)),
                )
                .anchor(FloatAnchor::Screen {
                    display: None,
                    placement: Placement9::TopLeft,
                    offset: point(px(2000.), px(1200.)),
                }),
                blank_view,
                cx,
            )
        })
        .unwrap();
    let snapshot = cx.read(floating_snapshot);
    assert_eq!(
        snapshot[1].bounds.origin,
        point(px(1800.), px(990.)),
        "display edge clamp, not the main-window clamp at (680, 510)"
    );
    let _ = opened_window(&clamped, cx);
    let _ = opened_window(&past_display, cx);
}
