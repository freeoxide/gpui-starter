//! Application entry points: one [`bootstrap`] shared by the native binary
//! and the wasm `start` entry, so both boot the same code path.

use gpui_kit::App;

#[cfg(target_family = "wasm")]
use wasm_bindgen::prelude::*;

/// Shared application bootstrap, invoked by the native `main` and the wasm
/// `start` entry alike.
pub fn bootstrap() {
    // First, so early failures surface.
    #[cfg(target_family = "wasm")]
    gpui_kit::platform::web_init();

    let preflight = crate::single_instance::preflight();
    if !preflight.should_start {
        return;
    }
    let startup_runtime = preflight.runtime;
    let startup_deep_link = preflight.initial_deep_link;

    #[cfg(not(target_family = "wasm"))]
    let app_runtime =
        gpui_kit::application().with_assets(crate::app::assets::CombinedAssets::new());

    // Wasm: force WebGL2 — Auto/WebGPU dies with "device lost" on software
    // rasterizers; WebGL2 is stable everywhere and renders identically.
    #[cfg(target_family = "wasm")]
    let app_runtime = gpui_kit::platform::application_with_web_backend(
        gpui_kit::platform::WebBackendPreference::WebGl,
    )
    .with_assets(crate::app::assets::CombinedAssets::new());
    let launch = move |cx: &mut App| {
        crate::app::init(cx);
        if let Some(runtime) = startup_runtime {
            crate::single_instance::install(runtime, cx);
        }
        if let Some(link) = startup_deep_link {
            crate::events::emit(crate::events::AppEventKind::DeepLinkReceived(link), cx);
        }

        #[cfg(all(
            any(target_os = "macos", target_os = "windows"),
            feature = "platform-pack"
        ))]
        crate::tray::setup(cx);

        cx.activate(true);
        crate::app::create_new_window("My App", cx);
    };

    // Native: `Platform::run` blocks for the whole app lifetime, so the stack
    // frame keeps the App alive.
    #[cfg(not(target_family = "wasm"))]
    app_runtime.run(launch);

    // Wasm: `run` returns immediately; leak the `run_embedded` handle so the
    // App lives for the page lifetime.
    #[cfg(target_family = "wasm")]
    std::mem::forget(app_runtime.run_embedded(launch));

    // Runs post-run only: the instance-mutex Global drops inside run()'s
    // frame, and spawning outside any App borrow avoids gpui's Win32
    // message-pump re-entrancy hazard. Never spawn from the Restart handler.
    #[cfg(not(target_family = "wasm"))]
    {
        if crate::app::is_reload_requested()
            && let Err(err) = crate::app::perform_reload()
        {
            // stderr + recent-errors carry why (tracing is torn down).
            let reason = format!("reload failed: {err:#}");
            eprintln!("[gpui_starter::reload] {reason}");
            crate::lifecycle::track_recent_error(reason);
        }
    }
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen(start)]
pub fn start() {
    bootstrap();
}
