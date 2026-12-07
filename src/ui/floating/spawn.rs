use std::rc::Rc;

use anyhow::anyhow;
use gpui_kit::{AnyView, AnyWindowHandle, App, Bounds, Pixels, Window};
#[cfg(target_family = "wasm")]
use gpui_kit::{Size, point};

#[cfg(not(target_family = "wasm"))]
use gpui_kit::{
    AppContext as _, AsyncApp, Entity, SharedString, Task, WindowBounds, WindowKind, WindowOptions,
};

use super::layer_shell::FloatSurface;
#[cfg(any(target_family = "wasm", test))]
use super::registry::set_entry;
use super::registry::{
    FloatingHandle, RegistryEntry, ViewFactory, floating_snapshot, remove_entry, set_entry_level,
};
#[cfg(not(target_family = "wasm"))]
use super::registry::{begin_open, land, open_stands};
#[cfg(not(target_family = "wasm"))]
use super::shell::FloatingShell;
use super::shims;
#[cfg(target_family = "wasm")]
use super::spec::window_is_open;
use super::spec::{
    AnchorResolution, FloatAnchor, FloatLevel, FloatingSpec, FloatingWindowId, resolve_anchor,
    resolve_bounds,
};

/// One float per id: a live id is closed first, so a reopen replaces it in
/// place instead of orphaning an OS window off the registry. A float still
/// opening goes the same way: its window closes when the open lands.
fn close_live_entry(id: &FloatingWindowId, cx: &mut App) {
    let live = floating_snapshot(cx)
        .into_iter()
        .find(|entry| &entry.id == id)
        .map(|entry| entry.handle);
    if let Some(handle) = live {
        close_floating(&handle, cx);
    }
}

/// Spawn a float for `spec`; errors when the anchor is unavailable. The float
/// registers at once under a by-id handle and its window opens asynchronously;
/// a window that fails to open is logged and unregisters the float.
/// A mid-dispatch Window anchor defers the open to the cycle's end and returns an inert handle.
#[cfg(not(target_family = "wasm"))]
pub fn spawn_floating(
    spec: FloatingSpec,
    build: impl Fn(&mut Window, &mut App) -> AnyView + 'static,
    cx: &mut App,
) -> anyhow::Result<FloatingHandle> {
    close_live_entry(spec.id(), cx);
    let interim_id = spec.id().clone();
    let bounds = match resolve_float_bounds_outcome(&spec, cx) {
        BoundsOutcome::Resolved(bounds) => bounds,
        BoundsOutcome::Blocked => {
            defer_past_dispatch(spec, build, cx);
            return Ok(FloatingHandle::Overlay(interim_id));
        }
        BoundsOutcome::Failed(err) => return Err(err),
    };
    open_floating_window(spec, build, bounds, cx)
}

/// Resolve-then-open with no deferral: the retry path after a dispatch
/// lease unwinds, where resolution must succeed or fail on its own merits.
#[cfg(not(target_family = "wasm"))]
fn spawn_floating_settled(
    spec: FloatingSpec,
    build: impl Fn(&mut Window, &mut App) -> AnyView + 'static,
    cx: &mut App,
) -> anyhow::Result<FloatingHandle> {
    // Two same-id defers can settle back to back; the later one replaces.
    close_live_entry(spec.id(), cx);
    let bounds = match resolve_float_bounds_outcome(&spec, cx) {
        BoundsOutcome::Resolved(bounds) => bounds,
        // Retries run un-leased, so a still-blocked anchor is a real failure.
        BoundsOutcome::Blocked => return Err(anyhow!("floating anchor unavailable")),
        BoundsOutcome::Failed(err) => return Err(err),
    };
    open_floating_window(spec, build, bounds, cx)
}

/// Effects flush after the anchor window's dispatch unwinds and releases its
/// update lease; the retry then resolves real anchor bounds.
#[cfg(not(target_family = "wasm"))]
fn defer_past_dispatch(
    spec: FloatingSpec,
    build: impl Fn(&mut Window, &mut App) -> AnyView + 'static,
    cx: &mut App,
) {
    cx.defer(move |cx| {
        if let Err(err) = spawn_floating_settled(spec, build, cx) {
            tracing::warn!(target: shims::LOG, error = %err, "deferred float spawn failed");
        }
    });
}

/// What opening a float's window needs once the float is registered.
#[cfg(not(target_family = "wasm"))]
struct FloatOpening {
    id: FloatingWindowId,
    /// Tag of the spawn this open belongs to.
    tag: u64,
    factory: ViewFactory,
    title: SharedString,
    chromeless: bool,
    click_through: bool,
}

/// How a float's window is asked for.
#[cfg(not(target_family = "wasm"))]
struct FloatWindowOptions {
    options: WindowOptions,
    /// The plain float a compositor that rejects the layer surface gets
    /// instead; `Some` only when `options` asks for a layer-shell window.
    plain: Option<WindowOptions>,
}

#[cfg(not(target_family = "wasm"))]
fn open_floating_window(
    spec: FloatingSpec,
    build: impl Fn(&mut Window, &mut App) -> AnyView + 'static,
    bounds: Bounds<Pixels>,
    cx: &mut App,
) -> anyhow::Result<FloatingHandle> {
    let factory: ViewFactory = Rc::new(build);
    #[cfg(target_os = "linux")]
    let plan = super::layer_shell::wayland::plan(&spec, cx);
    #[cfg(target_os = "linux")]
    let use_layer = plan.layer_options.is_some();
    #[cfg(not(target_os = "linux"))]
    let use_layer = false;
    if spec.layer_shell_spec().is_some() && !use_layer {
        super::layer_shell::note_ignored_once();
    }
    let make_options = |_use_layer: bool| -> WindowOptions {
        // Only the linux layer-shell branch mutates the options.
        #[cfg(target_os = "linux")]
        let mut options = float_window_options(&spec, bounds);
        #[cfg(not(target_os = "linux"))]
        let options = float_window_options(&spec, bounds);
        #[cfg(target_os = "linux")]
        if _use_layer && let Some(layer) = plan.layer_options.clone() {
            // Option set from crates/gpui/examples/layer_shell.rs at
            // zed@93d7456, the pinned snapshot's reference implementation.
            options.kind = WindowKind::LayerShell(layer);
            options.window_background = gpui_kit::WindowBackgroundAppearance::Transparent;
            options.display_id = plan.display_id;
        }
        options
    };
    let how = FloatWindowOptions {
        options: make_options(use_layer),
        plain: use_layer.then(|| make_options(false)),
    };
    let title = spec.window_title();
    let chromeless = spec.is_chromeless();
    let click_through = spec.is_click_through();
    let id = spec.id().clone();
    // gpui-pre 0.3.16 opens windows asynchronously: the float registers now
    // and gets its window handle once the open task resolves.
    let tag = begin_open(
        RegistryEntry {
            spec,
            bounds,
            handle: FloatingHandle::Overlay(id.clone()),
            build: factory.clone(),
            view: None,
            surface: if use_layer {
                FloatSurface::LayerShell
            } else {
                FloatSurface::Window
            },
        },
        cx,
    );
    let opening = FloatOpening {
        id: id.clone(),
        tag,
        factory,
        title,
        chromeless,
        click_through,
    };
    cx.spawn(async move |cx| {
        let opened = open_float(&opening, how, cx).await;
        let _ = cx.update(|cx| finish_open(&opening, opened, cx));
    })
    .detach();
    Ok(FloatingHandle::Overlay(id))
}

/// Asks for the float's window; the kit's Root hosts the shell.
#[cfg(not(target_family = "wasm"))]
fn request_float_window(
    options: WindowOptions,
    opening: &FloatOpening,
    cx: &mut App,
) -> Task<anyhow::Result<(AnyWindowHandle, Entity<FloatingShell>)>> {
    let title = opening.title.clone();
    let chromeless = opening.chromeless;
    let build_view = opening.factory.clone();
    gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_window_title(&title);
        let view = build_view(window, cx);
        cx.new(|cx| FloatingShell::new(title, view, chromeless, window, cx))
    })
}

/// Opens the window, retrying a layer surface the compositor rejected as a
/// plain float.
#[cfg(not(target_family = "wasm"))]
async fn open_float(
    opening: &FloatOpening,
    how: FloatWindowOptions,
    cx: &mut AsyncApp,
) -> anyhow::Result<(AnyWindowHandle, FloatSurface)> {
    let FloatWindowOptions { options, plain } = how;
    let first = cx
        .update(|cx| request_float_window(options, opening, cx))
        .await;
    let err = match first {
        Ok((window, _)) => {
            return Ok(match plain {
                Some(_) => {
                    cx.update(super::layer_shell::state::record_available);
                    (window, FloatSurface::LayerShell)
                }
                None => (window, FloatSurface::Window),
            });
        }
        Err(err) => err,
    };
    #[cfg(target_os = "linux")]
    let rejected = plain.is_some() && super::layer_shell::is_layer_shell_unsupported(&err);
    #[cfg(not(target_os = "linux"))]
    let rejected = false;
    let Some(options) = plain.filter(|_| rejected) else {
        return Err(err);
    };
    tracing::warn!(
        target: super::layer_shell::LOG,
        error = %err,
        "compositor rejected the layer surface; retrying as a plain float"
    );
    cx.update(|cx| super::layer_shell::state::record_unsupported(&err, cx));
    let opened = cx.update(|cx| request_float_window(options, opening, cx));
    opened
        .await
        .map(|(window, _)| (window, FloatSurface::Window))
}

/// Hands a registered float the window that just opened for it, or closes
/// that window when the float was closed or respawned while it was opening.
#[cfg(not(target_family = "wasm"))]
fn finish_open(
    opening: &FloatOpening,
    opened: anyhow::Result<(AnyWindowHandle, FloatSurface)>,
    cx: &mut App,
) {
    let (window, surface) = match opened {
        Ok(opened) => opened,
        Err(err) => {
            // A float respawned meanwhile belongs to the newer spawn.
            if open_stands(&opening.id, opening.tag, cx) {
                remove_entry(&opening.id, cx);
            }
            tracing::warn!(target: shims::LOG, error = %err, "float spawn failed");
            return;
        }
    };
    if !open_stands(&opening.id, opening.tag, cx) {
        let _ = window.update(cx, |_, window, _| window.remove_window());
        return;
    }
    land(&opening.id, window, surface, cx);
    if opening.click_through {
        let applied = window
            .update(cx, |_, window, _| shims::set_click_through(window, true))
            .unwrap_or(false);
        if !applied {
            tracing::debug!(
                target: shims::LOG,
                "click-through not applied at spawn (no shim or unsupported handle)"
            );
        }
    }
}

#[cfg(target_family = "wasm")]
pub fn spawn_floating(
    spec: FloatingSpec,
    build: impl Fn(&mut Window, &mut App) -> AnyView + 'static,
    cx: &mut App,
) -> anyhow::Result<FloatingHandle> {
    close_live_entry(spec.id(), cx);
    if spec.layer_shell_spec().is_some() {
        super::layer_shell::note_ignored_once();
    }
    let root = crate::app::window::root_window(cx)
        .ok_or_else(|| anyhow!("no main window to host overlay float"))?;
    let interim_id = spec.id().clone();
    let bounds = match resolve_overlay_bounds(&root, spec.float_anchor(), spec.size(), cx) {
        OverlayOutcome::Bounds(bounds) => bounds,
        OverlayOutcome::Blocked => {
            cx.defer(move |cx| {
                if let Err(err) = spawn_floating_settled(spec, build, cx) {
                    tracing::warn!(
                        target: shims::LOG,
                        error = %err,
                        "deferred overlay float spawn failed"
                    );
                }
            });
            return Ok(FloatingHandle::Overlay(interim_id));
        }
        OverlayOutcome::Failed(err) => return Err(err),
    };
    let factory: ViewFactory = Rc::new(build);
    register_overlay(spec, factory, bounds, &root, cx)
}

/// Resolve-then-register with no deferral: the retry path after the main
/// window's dispatch lease unwinds.
#[cfg(target_family = "wasm")]
fn spawn_floating_settled(
    spec: FloatingSpec,
    build: impl Fn(&mut Window, &mut App) -> AnyView + 'static,
    cx: &mut App,
) -> anyhow::Result<FloatingHandle> {
    // Two same-id defers can settle back to back; the later one replaces.
    close_live_entry(spec.id(), cx);
    let root = crate::app::window::root_window(cx)
        .ok_or_else(|| anyhow!("no main window to host overlay float"))?;
    let bounds = overlay_bounds(&root, spec.float_anchor(), spec.size(), cx)?;
    let factory: ViewFactory = Rc::new(build);
    register_overlay(spec, factory, bounds, &root, cx)
}

/// Spawn a Screen-anchored float that survives the main window closing:
/// native never reads the root window; wasm hosts it as a root overlay.
pub fn spawn_screen_floating(
    spec: FloatingSpec,
    build: impl Fn(&mut Window, &mut App) -> AnyView + 'static,
    cx: &mut App,
) -> anyhow::Result<FloatingHandle> {
    if !matches!(spec.float_anchor(), FloatAnchor::Screen { .. }) {
        return Err(anyhow!("independent floats require a Screen anchor"));
    }
    spawn_floating(spec, build, cx)
}

#[cfg(target_family = "wasm")]
fn register_overlay(
    spec: FloatingSpec,
    factory: ViewFactory,
    bounds: Bounds<Pixels>,
    root: &AnyWindowHandle,
    cx: &mut App,
) -> anyhow::Result<FloatingHandle> {
    let view = root
        .update(cx, |_, window, cx| factory(window, cx))
        .map_err(|_| anyhow!("no main window to host overlay float"))?;
    let handle = FloatingHandle::Overlay(spec.id().clone());
    set_entry(
        RegistryEntry {
            spec,
            bounds,
            handle: handle.clone(),
            build: factory,
            view: Some(view),
            surface: FloatSurface::Window,
        },
        cx,
    );
    Ok(handle)
}

/// Returns true if the handle was open and is now closing/closed.
pub fn close_floating(handle: &FloatingHandle, cx: &mut App) -> bool {
    let window = handle.native_window(cx);
    let forgotten = match handle {
        FloatingHandle::Native(_) => false,
        // The close tracker prunes entries on a window's close event, which
        // a float still opening has no window to send.
        FloatingHandle::Overlay(id) => remove_entry(id, cx).is_some(),
    };
    window.is_some_and(|window| {
        window
            .update(cx, |_, window, _| window.remove_window())
            .is_ok()
    }) || forgotten
}

/// Runtime mouse pass-through on an open float. True when a platform shim acknowledged
/// it; false (overlay handle, wasm, test platform, gone window) is normal, not an error.
pub fn set_floating_click_through(handle: &FloatingHandle, enabled: bool, cx: &mut App) -> bool {
    handle
        .native_window(cx)
        .and_then(|window| {
            window
                .update(cx, |_, window, _| shims::set_click_through(window, enabled))
                .ok()
        })
        .unwrap_or(false)
}

/// Runtime always-on-top on an open float; success also updates the registry entry's level.
/// False, never an error, on overlay handles, Wayland, wasm, the test platform, or a gone window.
pub fn set_floating_always_on_top(handle: &FloatingHandle, enabled: bool, cx: &mut App) -> bool {
    let applied = handle
        .native_window(cx)
        .and_then(|window| {
            window
                .update(cx, |_, window, _| shims::set_always_on_top(window, enabled))
                .ok()
        })
        .unwrap_or(false);
    if applied {
        let level = if enabled {
            FloatLevel::AlwaysOnTop
        } else {
            FloatLevel::Floating
        };
        set_entry_level(handle, level, cx);
    }
    applied
}

pub fn close_all_floating(cx: &mut App) -> usize {
    let handles: Vec<FloatingHandle> = floating_snapshot(cx)
        .into_iter()
        .map(|entry| entry.handle)
        .collect();
    let count = handles.len();
    for handle in handles {
        close_floating(&handle, cx);
    }
    count
}

/// Recompute the anchor: native floats close and reopen (gpui has no move API), losing
/// content state; overlay floats only update their stored bounds.
pub fn respawn_floating(id: &FloatingWindowId, cx: &mut App) -> bool {
    let Some(entry) = remove_entry(id, cx) else {
        return false;
    };
    // An overlay pane keeps its view and only moves.
    #[cfg(target_family = "wasm")]
    if let FloatingHandle::Overlay(_) = entry.handle {
        let mut entry = entry;
        if let Some(root) = crate::app::window::root_window(cx)
            && let Ok(bounds) =
                overlay_bounds(&root, entry.spec.float_anchor(), entry.spec.size(), cx)
        {
            entry.bounds = bounds;
            set_entry(entry, cx);
            return true;
        }
        return false;
    }
    // A float still opening has no window to close. Its entry is already
    // gone, so the open in flight closes its own window when it lands.
    if let FloatingHandle::Native(old_window) = &entry.handle {
        let _ = old_window.update(cx, |_, window, _| window.remove_window());
    }
    let factory = entry.build;
    let spec = entry.spec;
    spawn_floating(spec, move |window, cx| factory(window, cx), cx).is_ok()
}

// Floats are widget panels: no titlebar anywhere, so no traffic lights or WM
// close/min/max. Esc (DismissFloating) and the owning manager close them.
#[cfg(not(target_family = "wasm"))]
fn float_window_options(spec: &FloatingSpec, bounds: Bounds<Pixels>) -> WindowOptions {
    let level = spec.float_level();
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: None,
        focus: spec.is_focus(),
        kind: match level {
            FloatLevel::Floating => WindowKind::Floating,
            FloatLevel::AlwaysOnTop => WindowKind::PopUp,
        },
        is_resizable: spec.is_resizable() && level != FloatLevel::AlwaysOnTop,
        is_minimizable: false,
        is_movable: spec.is_movable(),
        window_min_size: spec.min_window_size(),
        app_id: Some("gpui-starter".to_string()),
        // Server-side decorations would draw a WM titlebar with window buttons.
        #[cfg(target_os = "linux")]
        window_decorations: Some(gpui_kit::WindowDecorations::Client),
        ..Default::default()
    }
}

#[cfg(not(target_family = "wasm"))]
enum BoundsOutcome {
    Resolved(Bounds<Pixels>),
    /// A live anchor window's dispatch holds the update lease; the same
    /// resolution succeeds once the cycle settles.
    Blocked,
    Failed(anyhow::Error),
}

#[cfg(not(target_family = "wasm"))]
fn resolve_float_bounds_outcome(spec: &FloatingSpec, cx: &mut App) -> BoundsOutcome {
    let anchor = spec.float_anchor();
    match resolve_anchor(anchor, cx) {
        AnchorResolution::Resolved((anchor_bounds, clamp_bounds)) => {
            BoundsOutcome::Resolved(resolve_bounds(
                anchor_bounds,
                clamp_bounds,
                spec.size(),
                anchor.placement(),
                anchor.offset(),
            ))
        }
        AnchorResolution::DispatchBlocked => BoundsOutcome::Blocked,
        AnchorResolution::Unavailable => {
            BoundsOutcome::Failed(anyhow!("floating anchor unavailable"))
        }
    }
}

#[cfg(target_family = "wasm")]
enum OverlayOutcome {
    Bounds(Bounds<Pixels>),
    /// The main window's own dispatch holds its update lease; either the
    /// anchor window or the root blocks the bounds read.
    Blocked,
    Failed(anyhow::Error),
}

#[cfg(target_family = "wasm")]
fn resolve_overlay_bounds(
    root: &AnyWindowHandle,
    anchor: &FloatAnchor,
    size: Size<Pixels>,
    cx: &mut App,
) -> OverlayOutcome {
    let (anchor_bounds, clamp_bounds) = match resolve_anchor(anchor, cx) {
        AnchorResolution::Resolved(bounds) => bounds,
        AnchorResolution::DispatchBlocked => return OverlayOutcome::Blocked,
        AnchorResolution::Unavailable => {
            return OverlayOutcome::Failed(anyhow!("floating anchor unavailable"));
        }
    };
    let screen = resolve_bounds(
        anchor_bounds,
        clamp_bounds,
        size,
        anchor.placement(),
        anchor.offset(),
    );
    let Some(root_bounds) = root
        .update(cx, |_, window, _| window.window_bounds().get_bounds())
        .ok()
    else {
        // Open + un-updatable is the dispatch lease; closed is a real failure.
        return if window_is_open(root, cx) {
            OverlayOutcome::Blocked
        } else {
            OverlayOutcome::Failed(anyhow!("no main window to host overlay float"))
        };
    };
    OverlayOutcome::Bounds(Bounds {
        origin: point(
            screen.origin.x - root_bounds.origin.x,
            screen.origin.y - root_bounds.origin.y,
        ),
        size: screen.size,
    })
}

#[cfg(target_family = "wasm")]
fn overlay_bounds(
    root: &AnyWindowHandle,
    anchor: &FloatAnchor,
    size: Size<Pixels>,
    cx: &mut App,
) -> anyhow::Result<Bounds<Pixels>> {
    match resolve_overlay_bounds(root, anchor, size, cx) {
        OverlayOutcome::Bounds(bounds) => Ok(bounds),
        OverlayOutcome::Blocked => Err(anyhow!("floating anchor unavailable")),
        OverlayOutcome::Failed(err) => Err(err),
    }
}

#[cfg(test)]
#[path = "spawn.test.rs"]
mod spawn_test;
