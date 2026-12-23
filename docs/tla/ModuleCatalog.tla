---- MODULE ModuleCatalog ----
EXTENDS Naturals
VARIABLE tick
Modules == {"about", "analytics", "audio", "auth-core", "auth-social", "canvas", "canvas-showcase", "collab-canvas", "core", "desktop-widgets", "devtools", "diagnostics", "error-playground", "floating-ui", "form", "gallery", "gpui-form", "gpui-query", "home", "image-editor", "infinite-canvas", "locale-zh", "menubar-charts", "microphone", "model-viewer", "music", "notch", "notifications", "platform-pack", "query-devtools-v2", "query-playground", "settings", "shader-canvas", "sign-in", "storage-sqlite", "system-controls", "telemetry-otlp", "tutorial", "updater", "waveform", "wgpu"}
Presets == {"full", "minimal", "standard"}
CoreIds == {"about", "core", "error-playground", "home", "settings"}
TierOf == [m \in Modules |-> IF m = "about" THEN "core"
ELSE IF m = "analytics" THEN "experimental"
ELSE IF m = "audio" THEN "addable"
ELSE IF m = "auth-core" THEN "standard"
ELSE IF m = "auth-social" THEN "addable"
ELSE IF m = "canvas" THEN "addable"
ELSE IF m = "canvas-showcase" THEN "addable"
ELSE IF m = "collab-canvas" THEN "addable"
ELSE IF m = "core" THEN "core"
ELSE IF m = "desktop-widgets" THEN "experimental"
ELSE IF m = "devtools" THEN "addable"
ELSE IF m = "diagnostics" THEN "standard"
ELSE IF m = "error-playground" THEN "core"
ELSE IF m = "floating-ui" THEN "experimental"
ELSE IF m = "form" THEN "standard"
ELSE IF m = "gallery" THEN "experimental"
ELSE IF m = "gpui-form" THEN "standard"
ELSE IF m = "gpui-query" THEN "standard"
ELSE IF m = "home" THEN "core"
ELSE IF m = "image-editor" THEN "addable"
ELSE IF m = "infinite-canvas" THEN "addable"
ELSE IF m = "locale-zh" THEN "standard"
ELSE IF m = "menubar-charts" THEN "experimental"
ELSE IF m = "microphone" THEN "addable"
ELSE IF m = "model-viewer" THEN "experimental"
ELSE IF m = "music" THEN "addable"
ELSE IF m = "notch" THEN "experimental"
ELSE IF m = "notifications" THEN "standard"
ELSE IF m = "platform-pack" THEN "addable"
ELSE IF m = "query-devtools-v2" THEN "addable"
ELSE IF m = "query-playground" THEN "standard"
ELSE IF m = "settings" THEN "core"
ELSE IF m = "shader-canvas" THEN "experimental"
ELSE IF m = "sign-in" THEN "standard"
ELSE IF m = "storage-sqlite" THEN "standard"
ELSE IF m = "system-controls" THEN "experimental"
ELSE IF m = "telemetry-otlp" THEN "addable"
ELSE IF m = "tutorial" THEN "addable"
ELSE IF m = "updater" THEN "addable"
ELSE IF m = "waveform" THEN "addable"
ELSE IF m = "wgpu" THEN "experimental"
ELSE ""]
ReqOf == [m \in Modules |-> IF m = "about" THEN {}
ELSE IF m = "analytics" THEN {}
ELSE IF m = "audio" THEN {"waveform"}
ELSE IF m = "auth-core" THEN {}
ELSE IF m = "auth-social" THEN {"auth-core"}
ELSE IF m = "canvas" THEN {}
ELSE IF m = "canvas-showcase" THEN {"canvas"}
ELSE IF m = "collab-canvas" THEN {"canvas"}
ELSE IF m = "core" THEN {}
ELSE IF m = "desktop-widgets" THEN {"floating-ui", "menubar-charts", "system-controls", "tutorial"}
ELSE IF m = "devtools" THEN {}
ELSE IF m = "diagnostics" THEN {"auth-core", "notifications", "storage-sqlite"}
ELSE IF m = "error-playground" THEN {}
ELSE IF m = "floating-ui" THEN {}
ELSE IF m = "form" THEN {"gpui-form"}
ELSE IF m = "gallery" THEN {"canvas", "floating-ui", "menubar-charts", "notch", "tutorial", "waveform"}
ELSE IF m = "gpui-form" THEN {}
ELSE IF m = "gpui-query" THEN {}
ELSE IF m = "home" THEN {}
ELSE IF m = "image-editor" THEN {"canvas"}
ELSE IF m = "infinite-canvas" THEN {"canvas"}
ELSE IF m = "locale-zh" THEN {}
ELSE IF m = "menubar-charts" THEN {"floating-ui"}
ELSE IF m = "microphone" THEN {"audio", "waveform"}
ELSE IF m = "model-viewer" THEN {"wgpu"}
ELSE IF m = "music" THEN {}
ELSE IF m = "notch" THEN {"floating-ui"}
ELSE IF m = "notifications" THEN {}
ELSE IF m = "platform-pack" THEN {}
ELSE IF m = "query-devtools-v2" THEN {"gpui-query", "query-playground"}
ELSE IF m = "query-playground" THEN {"gpui-query"}
ELSE IF m = "settings" THEN {}
ELSE IF m = "shader-canvas" THEN {"canvas", "wgpu"}
ELSE IF m = "sign-in" THEN {"auth-core", "auth-social", "gpui-form"}
ELSE IF m = "storage-sqlite" THEN {}
ELSE IF m = "system-controls" THEN {}
ELSE IF m = "telemetry-otlp" THEN {}
ELSE IF m = "tutorial" THEN {}
ELSE IF m = "updater" THEN {"notifications"}
ELSE IF m = "waveform" THEN {}
ELSE IF m = "wgpu" THEN {}
ELSE {}]
ConflictOf == [m \in Modules |-> IF m = "about" THEN {}
ELSE IF m = "analytics" THEN {}
ELSE IF m = "audio" THEN {}
ELSE IF m = "auth-core" THEN {}
ELSE IF m = "auth-social" THEN {}
ELSE IF m = "canvas" THEN {}
ELSE IF m = "canvas-showcase" THEN {}
ELSE IF m = "collab-canvas" THEN {}
ELSE IF m = "core" THEN {}
ELSE IF m = "desktop-widgets" THEN {}
ELSE IF m = "devtools" THEN {}
ELSE IF m = "diagnostics" THEN {}
ELSE IF m = "error-playground" THEN {}
ELSE IF m = "floating-ui" THEN {}
ELSE IF m = "form" THEN {}
ELSE IF m = "gallery" THEN {}
ELSE IF m = "gpui-form" THEN {}
ELSE IF m = "gpui-query" THEN {}
ELSE IF m = "home" THEN {}
ELSE IF m = "image-editor" THEN {}
ELSE IF m = "infinite-canvas" THEN {}
ELSE IF m = "locale-zh" THEN {}
ELSE IF m = "menubar-charts" THEN {}
ELSE IF m = "microphone" THEN {}
ELSE IF m = "model-viewer" THEN {}
ELSE IF m = "music" THEN {}
ELSE IF m = "notch" THEN {}
ELSE IF m = "notifications" THEN {}
ELSE IF m = "platform-pack" THEN {}
ELSE IF m = "query-devtools-v2" THEN {}
ELSE IF m = "query-playground" THEN {}
ELSE IF m = "settings" THEN {}
ELSE IF m = "shader-canvas" THEN {}
ELSE IF m = "sign-in" THEN {}
ELSE IF m = "storage-sqlite" THEN {}
ELSE IF m = "system-controls" THEN {}
ELSE IF m = "telemetry-otlp" THEN {}
ELSE IF m = "tutorial" THEN {}
ELSE IF m = "updater" THEN {}
ELSE IF m = "waveform" THEN {}
ELSE IF m = "wgpu" THEN {}
ELSE {}]
PlatformsOf == [m \in Modules |-> IF m = "about" THEN {"any"}
ELSE IF m = "analytics" THEN {"any"}
ELSE IF m = "audio" THEN {"native-only", "wasm-stub"}
ELSE IF m = "auth-core" THEN {"any"}
ELSE IF m = "auth-social" THEN {"native-only"}
ELSE IF m = "canvas" THEN {"any"}
ELSE IF m = "canvas-showcase" THEN {"any"}
ELSE IF m = "collab-canvas" THEN {"native-only", "wasm-stub"}
ELSE IF m = "core" THEN {"any"}
ELSE IF m = "desktop-widgets" THEN {"native-only", "wasm-stub"}
ELSE IF m = "devtools" THEN {"any"}
ELSE IF m = "diagnostics" THEN {"any"}
ELSE IF m = "error-playground" THEN {"any"}
ELSE IF m = "floating-ui" THEN {"any"}
ELSE IF m = "form" THEN {"any"}
ELSE IF m = "gallery" THEN {"any"}
ELSE IF m = "gpui-form" THEN {"any"}
ELSE IF m = "gpui-query" THEN {"any"}
ELSE IF m = "home" THEN {"any"}
ELSE IF m = "image-editor" THEN {"any"}
ELSE IF m = "infinite-canvas" THEN {"any"}
ELSE IF m = "locale-zh" THEN {"any"}
ELSE IF m = "menubar-charts" THEN {"native-only", "wasm-stub"}
ELSE IF m = "microphone" THEN {"native-only", "wasm-stub"}
ELSE IF m = "model-viewer" THEN {"native-only", "wasm-stub"}
ELSE IF m = "music" THEN {"any"}
ELSE IF m = "notch" THEN {"native-only", "wasm-stub"}
ELSE IF m = "notifications" THEN {"any"}
ELSE IF m = "platform-pack" THEN {"native-only"}
ELSE IF m = "query-devtools-v2" THEN {"any"}
ELSE IF m = "query-playground" THEN {"any"}
ELSE IF m = "settings" THEN {"any"}
ELSE IF m = "shader-canvas" THEN {"native-only", "wasm-stub"}
ELSE IF m = "sign-in" THEN {"any"}
ELSE IF m = "storage-sqlite" THEN {"any"}
ELSE IF m = "system-controls" THEN {"native-only", "wasm-stub"}
ELSE IF m = "telemetry-otlp" THEN {"any"}
ELSE IF m = "tutorial" THEN {"any"}
ELSE IF m = "updater" THEN {"native-only"}
ELSE IF m = "waveform" THEN {"any"}
ELSE IF m = "wgpu" THEN {"native-only", "wasm-stub"}
ELSE {}]
AllowsNative == [m \in Modules |-> IF m \in {"about", "analytics", "audio", "auth-core", "auth-social", "canvas", "canvas-showcase", "collab-canvas", "core", "desktop-widgets", "devtools", "diagnostics", "error-playground", "floating-ui", "form", "gallery", "gpui-form", "gpui-query", "home", "image-editor", "infinite-canvas", "locale-zh", "menubar-charts", "microphone", "model-viewer", "music", "notch", "notifications", "platform-pack", "query-devtools-v2", "query-playground", "settings", "shader-canvas", "sign-in", "storage-sqlite", "system-controls", "telemetry-otlp", "tutorial", "updater", "waveform", "wgpu"} THEN TRUE ELSE FALSE]
AllowsWasm == [m \in Modules |-> IF m \in {"about", "analytics", "audio", "auth-core", "canvas", "canvas-showcase", "collab-canvas", "core", "desktop-widgets", "devtools", "diagnostics", "error-playground", "floating-ui", "form", "gallery", "gpui-form", "gpui-query", "home", "image-editor", "infinite-canvas", "locale-zh", "menubar-charts", "microphone", "model-viewer", "music", "notch", "notifications", "query-devtools-v2", "query-playground", "settings", "shader-canvas", "sign-in", "storage-sqlite", "system-controls", "telemetry-otlp", "tutorial", "waveform", "wgpu"} THEN TRUE ELSE FALSE]
HostOf == [m \in Modules |-> IF m = "about" THEN {"about"}
ELSE IF m = "analytics" THEN {"analytics"}
ELSE IF m = "audio" THEN {"audio"}
ELSE IF m = "auth-core" THEN {}
ELSE IF m = "auth-social" THEN {}
ELSE IF m = "canvas" THEN {}
ELSE IF m = "canvas-showcase" THEN {"canvas-showcase"}
ELSE IF m = "collab-canvas" THEN {"multiuser-canvas"}
ELSE IF m = "core" THEN {}
ELSE IF m = "desktop-widgets" THEN {"desktop-widgets"}
ELSE IF m = "devtools" THEN {}
ELSE IF m = "diagnostics" THEN {"diagnostics"}
ELSE IF m = "error-playground" THEN {"error-playground"}
ELSE IF m = "floating-ui" THEN {"floating-ui"}
ELSE IF m = "form" THEN {"form"}
ELSE IF m = "gallery" THEN {"gallery"}
ELSE IF m = "gpui-form" THEN {}
ELSE IF m = "gpui-query" THEN {}
ELSE IF m = "home" THEN {"home"}
ELSE IF m = "image-editor" THEN {"image-editor"}
ELSE IF m = "infinite-canvas" THEN {"infinite-canvas"}
ELSE IF m = "locale-zh" THEN {}
ELSE IF m = "menubar-charts" THEN {}
ELSE IF m = "microphone" THEN {"microphone"}
ELSE IF m = "model-viewer" THEN {"model-viewer"}
ELSE IF m = "music" THEN {"music"}
ELSE IF m = "notch" THEN {}
ELSE IF m = "notifications" THEN {"notifications"}
ELSE IF m = "platform-pack" THEN {}
ELSE IF m = "query-devtools-v2" THEN {"query-devtools-v2"}
ELSE IF m = "query-playground" THEN {"query-playground"}
ELSE IF m = "settings" THEN {"settings"}
ELSE IF m = "shader-canvas" THEN {"shader-canvas"}
ELSE IF m = "sign-in" THEN {"sign-in"}
ELSE IF m = "storage-sqlite" THEN {}
ELSE IF m = "system-controls" THEN {"system-controls"}
ELSE IF m = "telemetry-otlp" THEN {}
ELSE IF m = "tutorial" THEN {}
ELSE IF m = "updater" THEN {}
ELSE IF m = "waveform" THEN {}
ELSE IF m = "wgpu" THEN {"wgpu"}
ELSE {}]
VariantOf == [m \in Modules |-> IF m = "about" THEN {"About"}
ELSE IF m = "analytics" THEN {"Analytics"}
ELSE IF m = "audio" THEN {"Audio"}
ELSE IF m = "auth-core" THEN {}
ELSE IF m = "auth-social" THEN {}
ELSE IF m = "canvas" THEN {}
ELSE IF m = "canvas-showcase" THEN {"CanvasShowcase"}
ELSE IF m = "collab-canvas" THEN {"MultiuserCanvas"}
ELSE IF m = "core" THEN {}
ELSE IF m = "desktop-widgets" THEN {"DesktopWidgets"}
ELSE IF m = "devtools" THEN {}
ELSE IF m = "diagnostics" THEN {"Diagnostics"}
ELSE IF m = "error-playground" THEN {"ErrorPlayground"}
ELSE IF m = "floating-ui" THEN {"FloatingUi"}
ELSE IF m = "form" THEN {"Form"}
ELSE IF m = "gallery" THEN {"Gallery"}
ELSE IF m = "gpui-form" THEN {}
ELSE IF m = "gpui-query" THEN {}
ELSE IF m = "home" THEN {"Home"}
ELSE IF m = "image-editor" THEN {"ImageEditor"}
ELSE IF m = "infinite-canvas" THEN {"InfiniteCanvas"}
ELSE IF m = "locale-zh" THEN {}
ELSE IF m = "menubar-charts" THEN {}
ELSE IF m = "microphone" THEN {"Microphone"}
ELSE IF m = "model-viewer" THEN {"ModelViewer"}
ELSE IF m = "music" THEN {"Music"}
ELSE IF m = "notch" THEN {}
ELSE IF m = "notifications" THEN {"Notifications"}
ELSE IF m = "platform-pack" THEN {}
ELSE IF m = "query-devtools-v2" THEN {"QueryDevToolsV2"}
ELSE IF m = "query-playground" THEN {"QueryPlayground"}
ELSE IF m = "settings" THEN {"Settings"}
ELSE IF m = "shader-canvas" THEN {"ShaderCanvas"}
ELSE IF m = "sign-in" THEN {"SignIn"}
ELSE IF m = "storage-sqlite" THEN {}
ELSE IF m = "system-controls" THEN {"SystemControls"}
ELSE IF m = "telemetry-otlp" THEN {}
ELSE IF m = "tutorial" THEN {}
ELSE IF m = "updater" THEN {}
ELSE IF m = "waveform" THEN {}
ELSE IF m = "wgpu" THEN {"Wgpu"}
ELSE {}]
TitleKeyOf == [m \in Modules |-> IF m = "about" THEN {"nav_about"}
ELSE IF m = "analytics" THEN {"nav_analytics"}
ELSE IF m = "audio" THEN {"nav_audio"}
ELSE IF m = "auth-core" THEN {}
ELSE IF m = "auth-social" THEN {}
ELSE IF m = "canvas" THEN {}
ELSE IF m = "canvas-showcase" THEN {"nav_canvas_showcase"}
ELSE IF m = "collab-canvas" THEN {"nav_multiuser_canvas"}
ELSE IF m = "core" THEN {}
ELSE IF m = "desktop-widgets" THEN {"nav_desktop_widgets"}
ELSE IF m = "devtools" THEN {}
ELSE IF m = "diagnostics" THEN {"nav_diagnostics"}
ELSE IF m = "error-playground" THEN {"nav_error_playground"}
ELSE IF m = "floating-ui" THEN {"nav_floating_ui"}
ELSE IF m = "form" THEN {"nav_form"}
ELSE IF m = "gallery" THEN {"nav_gallery"}
ELSE IF m = "gpui-form" THEN {}
ELSE IF m = "gpui-query" THEN {}
ELSE IF m = "home" THEN {"nav_home"}
ELSE IF m = "image-editor" THEN {"nav_image_editor"}
ELSE IF m = "infinite-canvas" THEN {"nav_infinite_canvas"}
ELSE IF m = "locale-zh" THEN {}
ELSE IF m = "menubar-charts" THEN {}
ELSE IF m = "microphone" THEN {"nav_microphone"}
ELSE IF m = "model-viewer" THEN {"nav_model_viewer"}
ELSE IF m = "music" THEN {"nav_music"}
ELSE IF m = "notch" THEN {}
ELSE IF m = "notifications" THEN {"nav_notifications"}
ELSE IF m = "platform-pack" THEN {}
ELSE IF m = "query-devtools-v2" THEN {"nav_query_devtools_v2"}
ELSE IF m = "query-playground" THEN {"nav_query_playground"}
ELSE IF m = "settings" THEN {"nav_settings"}
ELSE IF m = "shader-canvas" THEN {"nav_shader_canvas"}
ELSE IF m = "sign-in" THEN {"nav_sign_in"}
ELSE IF m = "storage-sqlite" THEN {}
ELSE IF m = "system-controls" THEN {"nav_system_controls"}
ELSE IF m = "telemetry-otlp" THEN {}
ELSE IF m = "tutorial" THEN {}
ELSE IF m = "updater" THEN {}
ELSE IF m = "waveform" THEN {}
ELSE IF m = "wgpu" THEN {"nav_wgpu"}
ELSE {}]
CmdOf == [m \in Modules |-> IF m = "about" THEN {"OpenAbout"}
ELSE IF m = "analytics" THEN {}
ELSE IF m = "audio" THEN {}
ELSE IF m = "auth-core" THEN {}
ELSE IF m = "auth-social" THEN {}
ELSE IF m = "canvas" THEN {}
ELSE IF m = "canvas-showcase" THEN {}
ELSE IF m = "collab-canvas" THEN {}
ELSE IF m = "core" THEN {"CheckConnectivity", "CopyDiagnostics", "OpenConfigFolder", "OpenLogsFolder", "Redo", "Restart", "StartDemoTask", "ThemeDark", "ThemeLight", "Undo"}
ELSE IF m = "desktop-widgets" THEN {"OpenDesktopWidgets"}
ELSE IF m = "devtools" THEN {}
ELSE IF m = "diagnostics" THEN {"OpenDiagnostics"}
ELSE IF m = "error-playground" THEN {}
ELSE IF m = "floating-ui" THEN {}
ELSE IF m = "form" THEN {"OpenForm"}
ELSE IF m = "gallery" THEN {}
ELSE IF m = "gpui-form" THEN {}
ELSE IF m = "gpui-query" THEN {}
ELSE IF m = "home" THEN {"OpenHome"}
ELSE IF m = "image-editor" THEN {}
ELSE IF m = "infinite-canvas" THEN {}
ELSE IF m = "locale-zh" THEN {}
ELSE IF m = "menubar-charts" THEN {"OpenMenubarCharts"}
ELSE IF m = "microphone" THEN {}
ELSE IF m = "model-viewer" THEN {}
ELSE IF m = "music" THEN {}
ELSE IF m = "notch" THEN {}
ELSE IF m = "notifications" THEN {"OpenNotifications"}
ELSE IF m = "platform-pack" THEN {}
ELSE IF m = "query-devtools-v2" THEN {}
ELSE IF m = "query-playground" THEN {}
ELSE IF m = "settings" THEN {"OpenSettings"}
ELSE IF m = "shader-canvas" THEN {}
ELSE IF m = "sign-in" THEN {"SignIn", "SignOut"}
ELSE IF m = "storage-sqlite" THEN {}
ELSE IF m = "system-controls" THEN {"OpenSystemControls"}
ELSE IF m = "telemetry-otlp" THEN {}
ELSE IF m = "tutorial" THEN {"StartTour"}
ELSE IF m = "updater" THEN {}
ELSE IF m = "waveform" THEN {}
ELSE IF m = "wgpu" THEN {}
ELSE {}]
LocaleOf == [m \in Modules |-> IF m = "about" THEN {"about_", "command_about", "nav_about"}
ELSE IF m = "analytics" THEN {"analytics_", "nav_analytics"}
ELSE IF m = "audio" THEN {"audio_", "nav_audio"}
ELSE IF m = "auth-core" THEN {"auth_"}
ELSE IF m = "auth-social" THEN {}
ELSE IF m = "canvas" THEN {}
ELSE IF m = "canvas-showcase" THEN {"nav_canvas_showcase", "showcase_"}
ELSE IF m = "collab-canvas" THEN {"multiuser_", "nav_multiuser_canvas"}
ELSE IF m = "core" THEN {"command_check_connectivity", "command_copy_diagnostics", "command_copy_diagnostics_failed", "command_dark_mode", "command_light_mode", "command_open_config_folder", "command_open_logs_failed", "command_open_logs_folder", "command_reason_clipboard_unavailable", "command_reason_no_redo", "command_reason_no_undo", "command_reason_opener_unavailable", "command_reason_restart_unavailable", "command_redo", "command_restart", "command_start_demo_task", "command_undo", "desktop_action_failed", "first_run_", "menu_", "palette_", "sidebar_", "status_", "tab_title_", "tasks_", "titlebar_"}
ELSE IF m = "desktop-widgets" THEN {"command_desktop_widgets", "nav_desktop_widgets", "widgets_"}
ELSE IF m = "devtools" THEN {}
ELSE IF m = "diagnostics" THEN {"command_diagnostics", "diagnostics_", "nav_diagnostics"}
ELSE IF m = "error-playground" THEN {"error_playground_", "nav_error_playground", "render_error_"}
ELSE IF m = "floating-ui" THEN {"floating_ui_", "nav_floating_ui"}
ELSE IF m = "form" THEN {"command_form", "form_", "nav_form", "registration_form"}
ELSE IF m = "gallery" THEN {"nav_gallery"}
ELSE IF m = "gpui-form" THEN {"validation"}
ELSE IF m = "gpui-query" THEN {}
ELSE IF m = "home" THEN {"command_home", "home_", "nav_home"}
ELSE IF m = "image-editor" THEN {"image_editor_", "nav_image_editor"}
ELSE IF m = "infinite-canvas" THEN {"canvas_", "nav_infinite_canvas"}
ELSE IF m = "locale-zh" THEN {}
ELSE IF m = "menubar-charts" THEN {"command_menubar_charts", "command_reason_menubar_charts_unavailable", "menubar_charts_"}
ELSE IF m = "microphone" THEN {"microphone_", "nav_microphone"}
ELSE IF m = "model-viewer" THEN {"model_viewer_", "nav_model_viewer"}
ELSE IF m = "music" THEN {"music_", "nav_music"}
ELSE IF m = "notch" THEN {"notch_"}
ELSE IF m = "notifications" THEN {"command_notifications", "nav_notifications", "notifications_", "toast_"}
ELSE IF m = "platform-pack" THEN {"tray_"}
ELSE IF m = "query-devtools-v2" THEN {"nav_query_devtools_v2", "query_devtools_"}
ELSE IF m = "query-playground" THEN {"nav_query_playground", "query_playground_"}
ELSE IF m = "settings" THEN {"command_settings", "nav_settings", "settings_"}
ELSE IF m = "shader-canvas" THEN {"nav_shader_canvas", "shader_"}
ELSE IF m = "sign-in" THEN {"command_reason_signed_out", "command_sign_", "nav_sign_in", "sign_in_"}
ELSE IF m = "storage-sqlite" THEN {}
ELSE IF m = "system-controls" THEN {"command_system_controls", "nav_system_controls", "system_controls_"}
ELSE IF m = "telemetry-otlp" THEN {}
ELSE IF m = "tutorial" THEN {"tutorial_"}
ELSE IF m = "updater" THEN {"updates_"}
ELSE IF m = "waveform" THEN {}
ELSE IF m = "wgpu" THEN {"nav_wgpu", "wgpu_"}
ELSE {}]
AssetOf == [m \in Modules |-> IF m = "about" THEN {}
ELSE IF m = "analytics" THEN {"src/features/pages/analytics/fixtures/channels.json", "src/features/pages/analytics/fixtures/daily-series.json"}
ELSE IF m = "audio" THEN {}
ELSE IF m = "auth-core" THEN {}
ELSE IF m = "auth-social" THEN {}
ELSE IF m = "canvas" THEN {}
ELSE IF m = "canvas-showcase" THEN {}
ELSE IF m = "collab-canvas" THEN {}
ELSE IF m = "core" THEN {}
ELSE IF m = "desktop-widgets" THEN {}
ELSE IF m = "devtools" THEN {"assets/icons/inspector.svg"}
ELSE IF m = "diagnostics" THEN {}
ELSE IF m = "error-playground" THEN {}
ELSE IF m = "floating-ui" THEN {"assets/icons/window-close.svg", "assets/icons/window-maximize.svg", "assets/icons/window-minimize.svg", "assets/icons/window-restore.svg"}
ELSE IF m = "form" THEN {}
ELSE IF m = "gallery" THEN {"src/gallery/sections/**/assets/**", "src/gallery/sections/**/fixtures/**"}
ELSE IF m = "gpui-form" THEN {}
ELSE IF m = "gpui-query" THEN {}
ELSE IF m = "home" THEN {}
ELSE IF m = "image-editor" THEN {"src/features/pages/image_editor/assets/**"}
ELSE IF m = "infinite-canvas" THEN {}
ELSE IF m = "locale-zh" THEN {}
ELSE IF m = "menubar-charts" THEN {}
ELSE IF m = "microphone" THEN {}
ELSE IF m = "model-viewer" THEN {}
ELSE IF m = "music" THEN {}
ELSE IF m = "notch" THEN {}
ELSE IF m = "notifications" THEN {}
ELSE IF m = "platform-pack" THEN {}
ELSE IF m = "query-devtools-v2" THEN {}
ELSE IF m = "query-playground" THEN {}
ELSE IF m = "settings" THEN {}
ELSE IF m = "shader-canvas" THEN {}
ELSE IF m = "sign-in" THEN {}
ELSE IF m = "storage-sqlite" THEN {}
ELSE IF m = "system-controls" THEN {}
ELSE IF m = "telemetry-otlp" THEN {}
ELSE IF m = "tutorial" THEN {}
ELSE IF m = "updater" THEN {"src/services/updater_public_key.bin"}
ELSE IF m = "waveform" THEN {}
ELSE IF m = "wgpu" THEN {}
ELSE {}]
MigOf == [m \in Modules |-> IF m = "about" THEN {}
ELSE IF m = "analytics" THEN {}
ELSE IF m = "audio" THEN {}
ELSE IF m = "auth-core" THEN {}
ELSE IF m = "auth-social" THEN {}
ELSE IF m = "canvas" THEN {}
ELSE IF m = "canvas-showcase" THEN {}
ELSE IF m = "collab-canvas" THEN {}
ELSE IF m = "core" THEN {}
ELSE IF m = "desktop-widgets" THEN {}
ELSE IF m = "devtools" THEN {}
ELSE IF m = "diagnostics" THEN {}
ELSE IF m = "error-playground" THEN {}
ELSE IF m = "floating-ui" THEN {}
ELSE IF m = "form" THEN {}
ELSE IF m = "gallery" THEN {}
ELSE IF m = "gpui-form" THEN {}
ELSE IF m = "gpui-query" THEN {}
ELSE IF m = "home" THEN {}
ELSE IF m = "image-editor" THEN {}
ELSE IF m = "infinite-canvas" THEN {}
ELSE IF m = "locale-zh" THEN {}
ELSE IF m = "menubar-charts" THEN {}
ELSE IF m = "microphone" THEN {}
ELSE IF m = "model-viewer" THEN {}
ELSE IF m = "music" THEN {}
ELSE IF m = "notch" THEN {}
ELSE IF m = "notifications" THEN {}
ELSE IF m = "platform-pack" THEN {}
ELSE IF m = "query-devtools-v2" THEN {}
ELSE IF m = "query-playground" THEN {}
ELSE IF m = "settings" THEN {}
ELSE IF m = "shader-canvas" THEN {}
ELSE IF m = "sign-in" THEN {}
ELSE IF m = "storage-sqlite" THEN {"1", "2", "3"}
ELSE IF m = "system-controls" THEN {}
ELSE IF m = "telemetry-otlp" THEN {}
ELSE IF m = "tutorial" THEN {}
ELSE IF m = "updater" THEN {}
ELSE IF m = "waveform" THEN {}
ELSE IF m = "wgpu" THEN {}
ELSE {}]
SrvOf == [m \in Modules |-> IF m = "about" THEN {}
ELSE IF m = "analytics" THEN {}
ELSE IF m = "audio" THEN {}
ELSE IF m = "auth-core" THEN {}
ELSE IF m = "auth-social" THEN {}
ELSE IF m = "canvas" THEN {}
ELSE IF m = "canvas-showcase" THEN {}
ELSE IF m = "collab-canvas" THEN {"collab-server"}
ELSE IF m = "core" THEN {}
ELSE IF m = "desktop-widgets" THEN {}
ELSE IF m = "devtools" THEN {}
ELSE IF m = "diagnostics" THEN {}
ELSE IF m = "error-playground" THEN {}
ELSE IF m = "floating-ui" THEN {}
ELSE IF m = "form" THEN {}
ELSE IF m = "gallery" THEN {}
ELSE IF m = "gpui-form" THEN {}
ELSE IF m = "gpui-query" THEN {}
ELSE IF m = "home" THEN {}
ELSE IF m = "image-editor" THEN {}
ELSE IF m = "infinite-canvas" THEN {}
ELSE IF m = "locale-zh" THEN {}
ELSE IF m = "menubar-charts" THEN {}
ELSE IF m = "microphone" THEN {}
ELSE IF m = "model-viewer" THEN {}
ELSE IF m = "music" THEN {}
ELSE IF m = "notch" THEN {}
ELSE IF m = "notifications" THEN {}
ELSE IF m = "platform-pack" THEN {}
ELSE IF m = "query-devtools-v2" THEN {}
ELSE IF m = "query-playground" THEN {}
ELSE IF m = "settings" THEN {}
ELSE IF m = "shader-canvas" THEN {}
ELSE IF m = "sign-in" THEN {}
ELSE IF m = "storage-sqlite" THEN {}
ELSE IF m = "system-controls" THEN {}
ELSE IF m = "telemetry-otlp" THEN {}
ELSE IF m = "tutorial" THEN {}
ELSE IF m = "updater" THEN {}
ELSE IF m = "waveform" THEN {}
ELSE IF m = "wgpu" THEN {}
ELSE {}]
ClosureOf == [m \in Modules |-> IF m = "about" THEN {}
ELSE IF m = "analytics" THEN {}
ELSE IF m = "audio" THEN {"waveform"}
ELSE IF m = "auth-core" THEN {}
ELSE IF m = "auth-social" THEN {"auth-core"}
ELSE IF m = "canvas" THEN {}
ELSE IF m = "canvas-showcase" THEN {"canvas"}
ELSE IF m = "collab-canvas" THEN {"canvas"}
ELSE IF m = "core" THEN {}
ELSE IF m = "desktop-widgets" THEN {"floating-ui", "menubar-charts", "system-controls", "tutorial"}
ELSE IF m = "devtools" THEN {}
ELSE IF m = "diagnostics" THEN {"auth-core", "notifications", "storage-sqlite"}
ELSE IF m = "error-playground" THEN {}
ELSE IF m = "floating-ui" THEN {}
ELSE IF m = "form" THEN {"gpui-form"}
ELSE IF m = "gallery" THEN {"canvas", "floating-ui", "menubar-charts", "notch", "tutorial", "waveform"}
ELSE IF m = "gpui-form" THEN {}
ELSE IF m = "gpui-query" THEN {}
ELSE IF m = "home" THEN {}
ELSE IF m = "image-editor" THEN {"canvas"}
ELSE IF m = "infinite-canvas" THEN {"canvas"}
ELSE IF m = "locale-zh" THEN {}
ELSE IF m = "menubar-charts" THEN {"floating-ui"}
ELSE IF m = "microphone" THEN {"audio", "waveform"}
ELSE IF m = "model-viewer" THEN {"wgpu"}
ELSE IF m = "music" THEN {}
ELSE IF m = "notch" THEN {"floating-ui"}
ELSE IF m = "notifications" THEN {}
ELSE IF m = "platform-pack" THEN {}
ELSE IF m = "query-devtools-v2" THEN {"gpui-query", "query-playground"}
ELSE IF m = "query-playground" THEN {"gpui-query"}
ELSE IF m = "settings" THEN {}
ELSE IF m = "shader-canvas" THEN {"canvas", "wgpu"}
ELSE IF m = "sign-in" THEN {"auth-core", "auth-social", "gpui-form"}
ELSE IF m = "storage-sqlite" THEN {}
ELSE IF m = "system-controls" THEN {}
ELSE IF m = "telemetry-otlp" THEN {}
ELSE IF m = "tutorial" THEN {}
ELSE IF m = "updater" THEN {"notifications"}
ELSE IF m = "waveform" THEN {}
ELSE IF m = "wgpu" THEN {}
ELSE {}]
PresetReqOf == [p \in Presets |-> IF p = "full" THEN {"about", "analytics", "audio", "auth-core", "auth-social", "canvas", "canvas-showcase", "collab-canvas", "core", "desktop-widgets", "devtools", "diagnostics", "error-playground", "floating-ui", "form", "gallery", "gpui-form", "gpui-query", "home", "image-editor", "infinite-canvas", "locale-zh", "menubar-charts", "microphone", "model-viewer", "music", "notch", "notifications", "platform-pack", "query-devtools-v2", "query-playground", "settings", "shader-canvas", "sign-in", "storage-sqlite", "system-controls", "telemetry-otlp", "tutorial", "updater", "waveform", "wgpu"}
ELSE IF p = "minimal" THEN {"about", "core", "error-playground", "home", "settings"}
ELSE IF p = "standard" THEN {"about", "auth-core", "core", "diagnostics", "error-playground", "form", "gpui-form", "gpui-query", "home", "locale-zh", "notifications", "query-playground", "settings", "sign-in", "storage-sqlite"}
ELSE {}]
PresetResOf == [p \in Presets |-> IF p = "full" THEN {"about", "analytics", "audio", "auth-core", "auth-social", "canvas", "canvas-showcase", "collab-canvas", "core", "desktop-widgets", "devtools", "diagnostics", "error-playground", "floating-ui", "form", "gallery", "gpui-form", "gpui-query", "home", "image-editor", "infinite-canvas", "locale-zh", "menubar-charts", "microphone", "model-viewer", "music", "notch", "notifications", "platform-pack", "query-devtools-v2", "query-playground", "settings", "shader-canvas", "sign-in", "storage-sqlite", "system-controls", "telemetry-otlp", "tutorial", "updater", "waveform", "wgpu"}
ELSE IF p = "minimal" THEN {"about", "core", "error-playground", "home", "settings"}
ELSE IF p = "standard" THEN {"about", "auth-core", "auth-social", "core", "diagnostics", "error-playground", "form", "gpui-form", "gpui-query", "home", "locale-zh", "notifications", "query-playground", "settings", "sign-in", "storage-sqlite"}
ELSE {}]
AllHosts == UNION {HostOf[m] : m \in Modules}
FullHosts == UNION {HostOf[m] : m \in PresetResOf["full"]}
SymConflictOf(m) == ConflictOf[m] \union {x \in Modules : m \in ConflictOf[x]}
Resolve(S) == (S \union CoreIds \union UNION {ClosureOf[m] : m \in ((S \union CoreIds) \cap Modules)}) \cap Modules
NativeOnlyModules == {m \in Modules : AllowsNative[m] /\ ~AllowsWasm[m]}
WasmOkModules == {m \in Modules : AllowsWasm[m]}
WasmPosOf(m) == \E e \in PlatformsOf[m] : e \in {"any", "*", "all", "wasm", "web", "wasm-only", "wasm-stub"}
WasmNegOf(m) == \E e \in PlatformsOf[m] : e \in {"!wasm", "!web", "!wasm-only", "!wasm-stub", "!any", "!*", "!all"}
NativePosOf(m) == \E e \in PlatformsOf[m] : e \in {"any", "*", "all", "native", "desktop", "native-only", "not-wasm", "not-web"}
NativeNegOf(m) == \E e \in PlatformsOf[m] : e \in {"!native", "!desktop", "!native-only", "!not-wasm", "!not-web", "!any", "!*", "!all"}
AllowsWasmCalc(m) == ~WasmNegOf(m) /\ (PlatformsOf[m] = {} \/ WasmPosOf(m) \/ (\A e \in PlatformsOf[m] : e \in {"!wasm", "!web", "!wasm-only", "!wasm-stub", "!any", "!*", "!all", "!native", "!desktop", "!native-only", "!not-wasm", "!not-web"}))
AllowsNativeCalc(m) == ~NativeNegOf(m) /\ (PlatformsOf[m] = {} \/ NativePosOf(m) \/ (\A e \in PlatformsOf[m] : e \in {"!wasm", "!web", "!wasm-only", "!wasm-stub", "!any", "!*", "!all", "!native", "!desktop", "!native-only", "!not-wasm", "!not-web"}))
Init == tick = 0
Next == UNCHANGED tick
Spec == Init /\ [][Next]_tick
TypeOK == tick = 0
TierKnown == \A m \in Modules : TierOf[m] \in {"core", "standard", "addable", "experimental"}
CoreIdsMatchTier == CoreIds = {m \in Modules : TierOf[m] = "core"}
NoUnknownRequires == \A m \in Modules : ReqOf[m] \subseteq Modules
NoUnknownConflicts == \A m \in Modules : ConflictOf[m] \subseteq Modules
NoSelfConflict == \A m \in Modules : m \notin ConflictOf[m]
ClosureSubsetModules == \A m \in Modules : ClosureOf[m] \subseteq Modules
ClosureContainsRequires == \A m \in Modules : ReqOf[m] \subseteq ClosureOf[m]
ClosureTransitive == \A m \in Modules : \A x \in ClosureOf[m] : ClosureOf[x] \subseteq ClosureOf[m]
ClosureFixpoint == \A m \in Modules : ClosureOf[m] = ReqOf[m] \union UNION {ClosureOf[x] : x \in (ReqOf[m] \cap Modules)}
AcyclicRequires == \A m \in Modules : m \notin ClosureOf[m]
PresetRequestedMinimal == PresetReqOf["minimal"] = CoreIds
PresetRequestedStandard == PresetReqOf["standard"] = {m \in Modules : TierOf[m] \in {"core", "standard"}}
PresetRequestedFull == PresetReqOf["full"] = Modules
PresetResolvedIsClosure == \A p \in Presets : PresetResOf[p] = Resolve(PresetReqOf[p])
PresetRequiresClosed == \A p \in Presets : \A m \in PresetResOf[p] : ({m} \union ClosureOf[m]) \subseteq PresetResOf[p]
PresetCorePresent == \A p \in Presets : CoreIds \subseteq PresetResOf[p]
PresetConflictFree == \A p \in Presets : \A m \in PresetResOf[p] : SymConflictOf(m) \cap PresetResOf[p] = {}
PresetSubsetChain == PresetResOf["minimal"] \subseteq PresetResOf["standard"] /\ PresetResOf["standard"] \subseteq PresetResOf["full"]
FullResolvedAll == PresetResOf["full"] = Modules
EveryPageInFull == AllHosts = FullHosts
HostsDisjoint == \A a \in Modules : \A b \in Modules : a # b => HostOf[a] \cap HostOf[b] = {}
VariantsDisjoint == \A a \in Modules : \A b \in Modules : a # b => VariantOf[a] \cap VariantOf[b] = {}
CommandsDisjoint == \A a \in Modules : \A b \in Modules : a # b => CmdOf[a] \cap CmdOf[b] = {}
LocalesDisjoint == \A a \in Modules : \A b \in Modules : a # b => LocaleOf[a] \cap LocaleOf[b] = {}
AssetsDisjoint == \A a \in Modules : \A b \in Modules : a # b => AssetOf[a] \cap AssetOf[b] = {}
TitleKeysDisjoint == \A a \in Modules : \A b \in Modules : a # b => TitleKeyOf[a] \cap TitleKeyOf[b] = {}
MigrationsDisjoint == \A a \in Modules : \A b \in Modules : a # b => MigOf[a] \cap MigOf[b] = {}
PlatformFlagsMatchCalc == \A m \in Modules : AllowsWasm[m] = AllowsWasmCalc(m) /\ AllowsNative[m] = AllowsNativeCalc(m)
MinimalWasmRunnable == PresetResOf["minimal"] \subseteq WasmOkModules
NativeOnlyNotInWasmMinimal == NativeOnlyModules \cap PresetResOf["minimal"] = {}
ServersDisjoint == \A a \in Modules : \A b \in Modules : a # b => SrvOf[a] \cap SrvOf[b] = {}
====
