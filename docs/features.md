# Features and modules

Built from `modules.toml`, the module manifest at the repo root. Edit the
manifest and the module code when a module changes; the root wiring is
cfg-driven in `src/shell/page.rs` and `src/shell/root/app_root/state.rs`.
The Cargo feature column names generated-project features; the five core
modules (`core`, `home`, `settings`, `about`, `error-playground`) are
always present in the root build and have no root-package feature.

Tiers:

- `core`: locked pages and services. Always present, including in the
  minimal build and every generated project.
- `standard`: shipped by default in the root starter and removable in
  generated projects.
- `supported`: addable modules with full generator tests on pull requests.
- `experimental`: addable modules marked experimental in `list`, the
  wizard, and generated READMEs, may ship reduced sections, and run
  nightly single-add/remove generator checks.

Feature selections on the root `gpui-starter` package:

| Selection | Pages | Notes |
|---|---|---|
| `--no-default-features` (minimal preset) | 4 core pages | No heavy stacks. See the lean tree gate in `docs/demo-matrix.md`. |
| default (`standard`) | 9 pages | The shipped starter and the release build. |
| `--all-features` (`full`) | 25 pages | The showcase tree, including heavy stacks. `demo/full` wraps this. |

Non-page modules have no sidebar entry. They are pulled in by a page that
requires them, or selected directly as a Cargo feature on the root package.

| Module | Label | Cargo feature | Tier | Page (`variant` / host) | Requires | Dependencies |
|---|---|---|---|---|---|---|
| `core` | Core starter | `core` | core | - | - | anyhow, arboard, atomic-write-file, chrono, directories, flume, futures-util, fuzzy-matcher, global-hotkey, image, interprocess, js-sys, libc, quick-xml, network-interface, notify, objc2, objc2-app-kit, objc2-foundation, open, opentelemetry, rust-embed, rust-i18n, serde, serde_json, single-instance, sys-locale, tempfile, thiserror, tokio, tracing, tracing-appender, tracing-subscriber, unic-langid, url, uuid, wasm-bindgen, web-sys, web-time, windows |
| `home` | Home | `home` | core | Home (`home`) | - | - |
| `form` | Form | `form` | standard | Form (`form`) | gpui-form | gpui-form, koruma, koruma-collection |
| `settings` | Settings | `settings` | core | Settings (`settings`) | - | - |
| `notifications` | Notifications | `notifications` | standard | Notifications (`notifications`) | - | ashpd, async-trait, notify-rust, user-notify, wasm-bindgen, web-sys |
| `diagnostics` | Diagnostics | `diagnostics` | standard | Diagnostics (`diagnostics`) | auth-core, notifications, storage-sqlite | - |
| `query-playground` | Query Playground | `query` | standard | QueryPlayground (`query-playground`) | gpui-query | gpui-query, reqwest, serde_json, tokio |
| `query-devtools-v2` | Query DevTools V2 | `query-devtools` | supported | QueryDevToolsV2 (`query-devtools-v2`) | gpui-query | gpui-query |
| `error-playground` | Error Playground | `error-playground` | core | ErrorPlayground (`error-playground`) | - | reqwest, tokio |
| `about` | About | `about` | core | About (`about`) | - | - |
| `system-controls` | System Controls | `system-controls` | experimental | SystemControls (`system-controls`) | - | brightness, libpulse-binding, objc2-core-audio, objc2-foundation, objc2-io-bluetooth, starship-battery, windows, zbus |
| `gallery` | Gallery | `gallery` | experimental | Gallery (`gallery`) | canvas, floating-ui, menubar-charts, notch, tutorial, waveform | anyhow, futures-util, jiff, lsp-types, regex, rust-embed, serde, serde_json |
| `canvas-showcase` | Canvas Showcase | `canvas-showcase` | supported | CanvasShowcase (`canvas-showcase`) | canvas | image |
| `infinite-canvas` | Infinite Canvas | `infinite-canvas` | supported | InfiniteCanvas (`infinite-canvas`) | canvas | image |
| `collab-canvas` | Shared Canvas | `collab-canvas` | supported | MultiuserCanvas (`multiuser-canvas`) | canvas | collab-protocol, futures-util, rust_socketio, tokio |
| `floating-ui` | Floating UI | `floating-ui` | experimental | FloatingUi (`floating-ui`) | - | anyhow, objc2, objc2-app-kit, raw-window-handle, serde, windows, x11rb |
| `image-editor` | Image Editor | `image-editor` | supported | ImageEditor (`image-editor`) | canvas | anyhow, image |
| `microphone` | Microphone | `microphone` | supported | Microphone (`microphone`) | audio, waveform | block2, cpal, objc2, objc2-av-foundation, objc2-foundation, open, tokio |
| `audio` | Audio | `audio` | supported | Audio (`audio`) | waveform | cpal, hound, symphonia |
| `analytics` | Analytics | `analytics` | experimental | Analytics (`analytics`) | - | serde, serde_json |
| `music` | Music | `music` | supported | Music (`music`) | - | - |
| `sign-in` | Sign In | `sign-in` | standard | SignIn (`sign-in`) | auth-core, auth-social, gpui-form | gpui-auth, gpui-form, koruma, koruma-collection |
| `desktop-widgets` | Desktop Widgets | `desktop-widgets` | experimental | DesktopWidgets (`desktop-widgets`) | floating-ui, menubar-charts, system-controls, tutorial | - |
| `wgpu` | WGPU | `wgpu` | experimental | Wgpu (`wgpu`) | - | anyhow, wgpu |
| `shader-canvas` | Shader Canvas | `shader-canvas` | experimental | ShaderCanvas (`shader-canvas`) | canvas, wgpu | anyhow, wgpu |
| `model-viewer` | Model Viewer | `model-viewer` | experimental | ModelViewer (`model-viewer`) | wgpu | anyhow, wgpu |
| `canvas` | Canvas element | `canvas` | supported | - | - | - |
| `waveform` | Waveform | `waveform` | supported | - | - | rtrb, rustfft |
| `locale-zh` | Simplified Chinese locale | `locale-zh` | standard | - | - | - |
| `auth-social` | Social auth providers | `auth-social` | supported | - | auth-core | base64, chrono, ed25519-dalek, oauth2, openidconnect, reqwest, serde, serde_json, tempfile, tokio, url |
| `updater` | Updater | `updater` | supported | - | - | base64, ed25519-dalek, semver, serde, serde_json, sha2 |
| `platform-pack` | Platform pack (tray and deep links) | `platform-pack` | supported | - | - | crossbeam-channel, flume, tray-icon, windows, windows-registry |
| `telemetry-otlp` | Telemetry OTLP export | `otlp` | supported | - | - | opentelemetry, opentelemetry-otlp, opentelemetry_sdk |
| `devtools` | Element inspector devtools | `devtools` | supported | - | - | gpui-devtools |
| `storage-sqlite` | Storage (SQLite and OPFS) | `storage-sqlite` | standard | - | - | async-trait, js-sys, rusqlite, serde, serde_json, wasm-bindgen, web-sys |
| `auth-core` | Auth core (gpui-auth) | `auth-core` | standard | - | - | async-trait, gpui-auth, keyring |
| `gpui-form` | gpui-form | `gpui-form` | standard | - | - | gpui-form |
| `gpui-query` | gpui-query | `gpui-query` | standard | - | - | gpui-query |
| `notch` | Notch floater | `notch` | experimental | - | floating-ui | objc2, objc2-app-kit, objc2-foundation, raw-window-handle |
| `menubar-charts` | Menu-bar charts | `menubar-charts` | experimental | - | floating-ui | sysinfo |
| `tutorial` | Guided tour | `tutorial` | supported | - | - | - |
