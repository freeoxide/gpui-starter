use gpui_kit::component::{ActiveTheme as _, Root, WindowExt as _, text::markdown};
use gpui_kit::{App, KeyBinding};

use crate::services::actions::*;
use crate::services::locale::set_locale;
use crate::services::theme::set_theme_mode;

macro_rules! startup_step {
    ($cx:expr, $name:expr, $body:block) => {{
        crate::lifecycle::set_startup_step($name, $cx);
        // why: Instant::now panics at runtime on wasm.
        let _t = crate::platform::clock::Instant::now();
        $body;
        tracing::info!(
            target: "gpui_starter::startup",
            elapsed_ms = _t.elapsed().as_millis() as u64,
            "{} done",
            $name
        );
    }};
}

pub fn init(cx: &mut App) {
    // why: Instant::now panics at runtime on wasm.
    let startup_start = crate::platform::clock::Instant::now();

    // why: browser tabs have no system fonts, so resolve_font panics unless fonts register first.
    #[cfg(target_family = "wasm")]
    {
        let fonts = crate::platform::assets::embedded_font_bytes();
        let count = fonts.len();
        if let Err(err) = cx.text_system().add_fonts(fonts) {
            tracing::error!(
                target: "gpui_starter::startup",
                error = %err,
                "failed to register embedded fonts"
            );
        } else {
            tracing::info!(
                target: "gpui_starter::startup",
                count,
                "embedded fonts registered"
            );
        }
    }

    crate::lifecycle::install_panic_hook();

    // why: the first tracing subscriber wins, and events emitted before it are dropped.
    startup_step!(cx, "logging_init", {
        crate::logging::initialize(cx);
    });

    startup_step!(cx, "component_init", {
        gpui_kit::init(cx);
    });

    #[cfg(feature = "devtools")]
    startup_step!(cx, "devtools_init", {
        gpui_devtools::init(cx);
    });

    crate::lifecycle::set_stage(crate::lifecycle::LifecycleStage::Starting, cx);
    startup_step!(cx, "app_state_init", {
        crate::app_state::initialize(cx);
    });

    crate::lifecycle::set_app_data_dir(crate::app_state::paths(cx).data_dir.clone());
    let previous_crash = crate::lifecycle::check_previous_crash();
    if let Some(marker) = &previous_crash {
        tracing::warn!(
            target: "gpui_starter::lifecycle",
            marker = %marker,
            "previous crash detected"
        );
    }
    crate::lifecycle::write_crash_marker();

    #[cfg(all(target_os = "windows", feature = "platform-pack"))]
    startup_step!(cx, "deep_link_registration", {
        if let Err(reason) = crate::platform::deep_link_registration::ensure_deep_link_registered()
        {
            tracing::warn!(
                target: "gpui_starter::deep_link_registration",
                %reason,
                "deep-link scheme registration failed; continuing without it"
            );
        }
    });

    startup_step!(cx, "capabilities_init", {
        crate::capabilities::initialize(cx);
    });

    use crate::capabilities::Capability;
    const DEFAULT_ENABLED_CAPABILITIES: &[Capability] = &[
        Capability::APP_STATE,
        Capability::DEEP_LINKS,
        Capability::DIAGNOSTICS,
        #[cfg(feature = "notifications")]
        Capability::NOTIFICATION_INBOX,
        Capability::BACKGROUND_TASKS,
        Capability::STATUS_BAR,
        Capability::CONNECTIVITY,
        #[cfg(feature = "auth-core")]
        Capability::SESSION,
        Capability::FIRST_RUN,
        Capability::LAUNCHER,
        Capability::APP_MENU,
        Capability::COMMAND_REGISTRY,
        #[cfg(feature = "wgpu")]
        Capability::WGPU_EMBED,
        #[cfg(feature = "shader-canvas")]
        Capability::CANVAS_SHADERS,
        #[cfg(feature = "music")]
        Capability::MUSIC_PLAYBACK,
        #[cfg(feature = "tutorial")]
        Capability::TUTORIAL,
    ];
    for capability in DEFAULT_ENABLED_CAPABILITIES {
        crate::capabilities::set(
            *capability,
            crate::capabilities::CapabilityStatus::supported_enabled(),
            cx,
        );
    }
    #[cfg(feature = "menubar-charts")]
    crate::features::menubar_charts::init(cx);

    #[cfg(target_family = "wasm")]
    crate::capabilities::set(
        crate::capabilities::Capability::WGPU_EMBED,
        crate::capabilities::CapabilityStatus {
            supported: false,
            enabled: false,
            degraded: false,
            reason: Some(
                "Offscreen wgpu rendering is native-only; the web build ships no bridge.".into(),
            ),
            last_error: None,
        },
        cx,
    );

    #[cfg(target_family = "wasm")]
    crate::capabilities::set(
        crate::capabilities::Capability::CANVAS_SHADERS,
        crate::capabilities::CapabilityStatus {
            supported: false,
            enabled: false,
            degraded: true,
            reason: Some(
                "WGSL shader rendering needs an offscreen wgpu device; the web build ships no bridge.".into(),
            ),
            last_error: None,
        },
        cx,
    );

    let system_locale = crate::i18n::detect_system_locale();
    tracing::info!(
        target: "gpui_starter::startup",
        system_locale = %system_locale,
        "detected system locale"
    );
    #[cfg(feature = "gpui-form")]
    gpui_form::i18n::init(cx);

    let persisted = crate::app_state::config(cx);
    let locale_to_use = persisted.locale.unwrap_or(system_locale);
    set_locale(&locale_to_use, cx);

    #[cfg(all(target_family = "wasm", feature = "image-editor"))]
    crate::capabilities::set(
        crate::capabilities::Capability::IMAGE_EDITOR,
        crate::capabilities::CapabilityStatus::degraded(crate::i18n::localize(
            "image_editor_no_picker",
        )),
        cx,
    );
    #[cfg(not(target_family = "wasm"))]
    crate::capabilities::set(
        crate::capabilities::Capability::IMAGE_EDITOR,
        crate::capabilities::CapabilityStatus::supported_enabled(),
        cx,
    );

    crate::services::theme::register_embedded_themes(cx);
    if let Some(theme) = gpui_kit::component::ThemeRegistry::global(cx)
        .themes()
        .get(persisted.theme.as_str())
        .cloned()
    {
        gpui_kit::component::Theme::update(cx, |t| t.apply_config(&theme));
    }

    // why: the theme watcher create_dir_all()s missing dirs, so never point it at an absent path.
    #[cfg(not(target_family = "wasm"))]
    {
        let themes_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("themes");
        if themes_dir.exists() {
            let _ = gpui_kit::component::ThemeRegistry::watch_dir(
                themes_dir,
                cx,
                crate::services::theme::register_embedded_themes,
            );

            cx.observe_global::<gpui_kit::component::ThemeRegistry>(|cx| {
                crate::services::theme::ensure_embedded_themes(cx);
            })
            .detach();
        }
    }

    if let Some(show) = persisted.scrollbar_show {
        gpui_kit::component::Theme::set_scrollbar_mode(show, cx);
    }

    cx.observe_global::<gpui_kit::component::Theme>(move |cx| {
        let theme_name = cx.theme().theme_name().to_string();
        let scrollbar_show = cx.theme().scrollbar_mode;
        crate::app_state::update_config(cx, |config| {
            config.theme = theme_name;
            config.scrollbar_show = Some(scrollbar_show);
        });
    })
    .detach();

    cx.on_action(|switch: &SwitchTheme, cx| {
        if let Some(config) = gpui_kit::component::ThemeRegistry::global(cx)
            .themes()
            .get(&switch.0)
            .cloned()
        {
            gpui_kit::component::Theme::update(cx, |theme| theme.apply_config(&config));
        }
    });
    cx.on_action(|switch: &SwitchThemeMode, cx| {
        set_theme_mode(switch.0, cx);
    });
    cx.on_action(|locale: &SelectLocale, cx| {
        set_locale(&locale.0, cx);
    });

    cx.set_global(crate::events::AppEventQueue::default());
    cx.set_global(crate::features::command_palette::LauncherOpen(false));
    startup_step!(cx, "runtime_services_init", {
        crate::tasks::initialize(cx);
        crate::error_surface::initialize(cx);
        crate::undo_stack::initialize(cx);
        #[cfg(feature = "menubar-charts")]
        crate::commands::set_handler(
            crate::commands::CommandId::OpenMenubarCharts,
            |cx| {
                crate::features::menubar_charts::open_sheet(cx);
            },
            cx,
        );
        #[cfg(feature = "tutorial")]
        crate::commands::set_handler(
            crate::commands::CommandId::StartTour,
            |cx| {
                crate::features::tutorial::start(cx);
            },
            cx,
        );
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        if let Err(err) = crate::shortcuts::set_handler(
            crate::shortcuts::LAUNCHER,
            crate::features::command_palette::open_launcher,
            cx,
        ) {
            tracing::warn!(target: "gpui_starter::shortcuts", error = %err, "launcher shortcut handler registration failed");
        }
        crate::shortcuts::initialize(
            crate::app_state::with_config(cx, |c| c.global_shortcut_enabled),
            cx,
        );
        cx.set_global(crate::services::tokio_runtime::TokioRuntimeGlobal(
            crate::services::tokio_runtime::TokioRuntime::new(),
        ));
        crate::connectivity::initialize(cx);
        #[cfg(feature = "system-controls")]
        crate::system_controls::initialize(cx);
        crate::connectivity::check_now(cx);
        crate::desktop_actions::initialize(cx);
        crate::accessibility::initialize(cx);
        #[cfg(feature = "auth-core")]
        crate::secure_storage::initialize(cx);
        #[cfg(feature = "auth-core")]
        crate::session::initialize(cx);
        #[cfg(feature = "storage-sqlite")]
        crate::storage::initialize(cx);
        #[cfg(feature = "auth-core")]
        crate::services::auth::install(cx);
        #[cfg(all(not(target_family = "wasm"), feature = "auth-social"))]
        crate::services::auth_social::install(cx);
        #[cfg(feature = "auth-core")]
        crate::services::auth_ui::initialize(cx);
        #[cfg(feature = "audio")]
        crate::audio::initialize(cx);
        #[cfg(feature = "tutorial")]
        crate::features::tutorial::initialize(cx);

        #[cfg(all(not(target_family = "wasm"), feature = "storage-sqlite"))]
        crate::lifecycle::set_startup_step("db_migrations", cx);

        crate::telemetry::initialize(cx);
    });
    cx.on_window_closed(|cx, _| crate::accessibility::refresh(cx))
        .detach();
    crate::app::window::install_close_tracker(cx);
    crate::crash_report::initialize(cx);
    #[cfg(all(not(target_family = "wasm"), feature = "storage-sqlite"))]
    {
        let had_previous_crash = previous_crash.is_some();
        cx.observe_global::<crate::storage::StorageRuntime>(move |cx| {
            crate::crash_report::ingest_pending_reports(cx);
            if had_previous_crash {
                crate::crash_report::upload_pending_reports(cx);
            }
        })
        .detach();
    }
    #[cfg(target_family = "wasm")]
    {
        crate::crash_report::ingest_pending_reports(cx);
        if previous_crash.is_some() {
            crate::crash_report::upload_pending_reports(cx);
        }
    }
    crate::telemetry::record_event("app_runtime_initialized", cx);
    #[cfg(feature = "notifications")]
    crate::notifications::inbox::initialize(cx);
    #[cfg(feature = "notifications")]
    crate::notifications::initialize(cx);
    #[cfg(feature = "microphone")]
    crate::microphone::initialize(cx);
    #[cfg(feature = "floating-ui")]
    crate::ui::floating::init(cx);
    #[cfg(feature = "desktop-widgets")]
    crate::features::pages::desktop_widgets::init(cx);
    #[cfg(feature = "notch")]
    crate::features::notch::init(cx);
    #[cfg(feature = "floating-ui")]
    crate::features::pages::floating_ui::init(cx);
    #[cfg(feature = "updater")]
    crate::services::updater::initialize(cx);
    #[cfg(feature = "updater")]
    crate::services::updater::check_pending_swap(cx);

    #[cfg(target_family = "wasm")]
    startup_step!(cx, "web_integrations", {
        crate::shell::web::install(cx);
    });

    cx.bind_keys([
        crate::services::keys::binding(
            crate::services::keys::TOGGLE_SEARCH,
            ToggleSearch,
            None,
            cx,
        ),
        KeyBinding::new("/", ToggleSearch, Some("!Input")),
        crate::services::keys::binding(
            crate::services::keys::TOGGLE_QUICK_FLOAT,
            crate::shortcuts::ToggleQuickFloat,
            None,
            cx,
        ),
        #[cfg(target_os = "macos")]
        crate::services::keys::binding("secondary-q", Quit, None, cx),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("alt-f4", Quit, None),
        #[cfg(any(unix, windows))]
        KeyBinding::new("ctrl-r", Restart, None),
    ]);

    cx.on_action(|_: &crate::shortcuts::ToggleQuickFloat, cx| {
        crate::shortcuts::trigger(crate::shortcuts::QUICK_FLOAT, cx);
    });

    // why: the sync body must run before App::shutdown clears the window list.
    cx.on_app_quit(|cx| {
        crate::lifecycle::set_stage(crate::lifecycle::LifecycleStage::ShuttingDown, cx);
        crate::lifecycle::set_shutdown_step("flush_window_bounds", cx);
        crate::root::flush_window_bounds(cx);
        crate::lifecycle::set_shutdown_step("stop_ipc", cx);
        crate::single_instance::shutdown(cx);
        crate::lifecycle::set_shutdown_step("stop_watchers", cx);
        crate::desktop_actions::shutdown(cx);
        crate::lifecycle::set_shutdown_step("unregister_shortcuts", cx);
        crate::shortcuts::shutdown(cx);
        crate::lifecycle::set_shutdown_step("flush_config", cx);
        crate::app_state::force_save(cx);
        crate::lifecycle::set_shutdown_step("flush_storage", cx);
        #[cfg(feature = "storage-sqlite")]
        crate::storage::shutdown(cx);
        crate::lifecycle::set_shutdown_step("flush_telemetry", cx);
        crate::telemetry::record_event("app_shutdown_requested", cx);
        crate::telemetry::shutdown(cx);
        crate::lifecycle::set_shutdown_step("flush_logs", cx);
        crate::logging::shutdown(cx);
        crate::lifecycle::set_shutdown_step("flush_crash_reports", cx);
        let crash_flush = crate::crash_report::shutdown(cx);
        crate::lifecycle::set_shutdown_step("remove_crash_marker", cx);
        crate::lifecycle::remove_crash_marker();
        crash_flush
    })
    .detach();

    cx.on_action(|_: &Quit, cx| {
        crate::lifecycle::set_shutdown_step("begin_shutdown", cx);
        crate::lifecycle::set_stage(crate::lifecycle::LifecycleStage::ShuttingDown, cx);

        crate::lifecycle::set_shutdown_step("drain_tasks", cx);

        let drain = crate::tasks::drain_with_timeout(std::time::Duration::from_secs(5), cx);

        cx.spawn(async move |cx| {
            drain.await;

            // why: on_app_quit futures only get gpui's 200ms SHUTDOWN_TIMEOUT.
            let crash_flush = cx.update(crate::crash_report::shutdown);
            crash_flush.await;

            cx.update(|cx| {
                crate::lifecycle::set_shutdown_step("quit", cx);
                cx.quit();
            });
        })
        .detach();
    });

    cx.on_action(|_: &Restart, cx| {
        #[cfg(any(unix, windows))]
        {
            if crate::app::reload::relaunch_verdict_now()
                == crate::app::reload::RelaunchVerdict::SafeMode
            {
                tracing::warn!(
                    target: "gpui_starter::reload",
                    "restart refused: relaunch budget spent, staying running (safe mode)"
                );
                crate::lifecycle::track_recent_error(
                    "restart refused: relaunch budget spent (safe mode)".into(),
                );
                return;
            }
            crate::app::request_reload();
            crate::lifecycle::set_shutdown_step("restart", cx);
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = cx;
            tracing::warn!(
                target: "gpui_starter::reload",
                "restart requested on a platform without a native relaunch backend; ignoring"
            );
        }
        #[cfg(any(unix, windows))]
        {
            cx.defer(crate::services::actions::dispatch_quit);
        }
    });

    cx.on_action(|_: &About, cx| {
        if let Some(window) = cx.active_window().and_then(|w| w.downcast::<Root>()) {
            cx.defer(move |cx| {
                window
                    .update(cx, |_, window, cx| {
                        window.defer(cx, |window, cx| {
                            window.open_alert_dialog(cx, |alert, _, _| {
                                alert
                                    .title(crate::i18n::localize("about_title"))
                                    .description(markdown(format!(
                                        "GPUI Starter\n\n{}\n\n{}",
                                        crate::i18n::localize_with_args(
                                            "about_version",
                                            &[("version", env!("CARGO_PKG_VERSION"))]
                                        ),
                                        crate::i18n::localize("about_tagline")
                                    )))
                            });
                        });
                    })
                    .ok();
            });
        }
    });
    cx.on_action(|_: &OpenDiagnostics, cx| {
        crate::events::emit(
            crate::events::AppEventKind::Navigate(crate::routes::AppRoute::page(
                crate::page::Page::Diagnostics,
            )),
            cx,
        );
    });
    #[cfg(debug_assertions)]
    cx.on_action(|_: &TriggerTestPanic, _| {
        panic!("gpui-starter test panic action");
    });
    cx.on_action(|command: &ExecuteCommand, cx| {
        let availability = crate::commands::availability(command.0, cx);
        if !availability.enabled {
            let reason = availability
                .disabled_reason
                .as_ref()
                .map(|value| value.to_string())
                .unwrap_or_else(|| "command disabled".to_string());
            tracing::warn!(
                target: "gpui_starter::commands",
                command = ?command.0,
                reason = %reason,
                "command ignored"
            );
            return;
        }
        crate::commands::execute(command.0, cx);
    });

    cx.activate(true);
    crate::lifecycle::set_startup_step("running", cx);
    crate::lifecycle::set_stage(crate::lifecycle::LifecycleStage::Running, cx);

    tracing::info!(
        target: "gpui_starter::startup",
        total_elapsed_ms = startup_start.elapsed().as_millis() as u64,
        "startup complete"
    );
}
