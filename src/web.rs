use gpui_kit::App;

#[cfg(target_family = "wasm")]
use wasm_bindgen::prelude::*;

pub fn bootstrap() {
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
        gpui_kit::application().with_assets(crate::platform::assets::CombinedAssets::new());

    // why: Auto/WebGPU dies with "device lost" on software rasterizers; WebGL2 is stable.
    #[cfg(target_family = "wasm")]
    let app_runtime = gpui_kit::platform::application_with_web_backend(
        gpui_kit::platform::WebBackendPreference::WebGl,
    )
    .with_assets(crate::platform::assets::CombinedAssets::new());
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
        crate::app::create_new_window(crate::foundation::identity::APP_NAME, cx);
    };

    #[cfg(not(target_family = "wasm"))]
    app_runtime.run(launch);

    // why: wasm run returns immediately, so the run_embedded handle is leaked to outlive the page.
    #[cfg(target_family = "wasm")]
    std::mem::forget(app_runtime.run_embedded(launch));

    // why: spawning outside any App borrow avoids gpui's Win32 message-pump re-entrancy hazard.
    #[cfg(not(target_family = "wasm"))]
    {
        if crate::app::is_reload_requested()
            && let Err(err) = crate::app::perform_reload()
        {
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
