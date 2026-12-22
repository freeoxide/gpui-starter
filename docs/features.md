# Features and modules

`modules.toml` at the repo root defines every module. When a module changes, edit the manifest and the module code. The root wiring is cfg-driven in `src/shell/page.rs` and `src/shell/root/app_root/state.rs`.

The Cargo feature column is the feature name in generated projects. The five core modules (`core`, `home`, `settings`, `about`, `error-playground`) are always in the root build and have no root-package feature.

## Tiers

- `core`: locked pages and services. Always present, including the minimal build and every generated project.
- `standard`: in the root starter by default. Generated projects can remove them.
- `supported`: addable modules. The CLI prints this tier as `addable` ([docs/cli.md](cli.md)). Generated full projects build only on the nightly schedule (`.github/workflows/generated.yml`).
- `experimental`: addable modules marked `experimental` in `list`, the wizard, and generated READMEs. A nightly job runs an add-then-remove round trip for them (`.github/workflows/generated.yml`).

## Root feature selections

| Selection | Pages | Notes |
|---|---|---|
| `--no-default-features` (minimal) | 4 | Core pages only. The lean tree gates are in [docs/demo-matrix.md](demo-matrix.md). |
| default (`standard`) | 9 | The shipped starter and the release build. |
| `--features full` | 25 | The showcase, with heavy stacks. `demo/full` wraps it. |
| `--all-features` | 25 | `full` plus `otlp`, `devtools`, `ai-chat`, `notifications-portal` and `artifact`. CI uses it for the full lanes. |

Run each selection in its own invocation. Unifying features across the workspace hides missing dependencies ([CONTRIBUTING.md](../CONTRIBUTING.md#quality-gates)).

Non-page modules have no sidebar entry. A page that requires them pulls them in, or you select them as a Cargo feature on the root package.

## Modules

The Requires column is what the generator resolves. In the root package, `diagnostics`, `query-devtools`, `gallery` and `desktop-widgets` do not enable everything listed for them, so add the missing features yourself when you build one with `--no-default-features`.

| Module | Label | Cargo feature | Tier | Page (variant / host) | Requires |
|---|---|---|---|---|---|
| `core` | Core starter | `core` | core | - | - |
| `home` | Home | `home` | core | Home (`home`) | - |
| `form` | Form | `form` | standard | Form (`form`) | gpui-form |
| `settings` | Settings | `settings` | core | Settings (`settings`) | - |
| `notifications` | Notifications | `notifications` | standard | Notifications (`notifications`) | - |
| `diagnostics` | Diagnostics | `diagnostics` | standard | Diagnostics (`diagnostics`) | auth-core, notifications, storage-sqlite |
| `query-playground` | Query Playground | `query` | standard | QueryPlayground (`query-playground`) | gpui-query |
| `query-devtools-v2` | Query DevTools V2 | `query-devtools` | supported | QueryDevToolsV2 (`query-devtools-v2`) | gpui-query |
| `error-playground` | Error Playground | `error-playground` | core | ErrorPlayground (`error-playground`) | - |
| `about` | About | `about` | core | About (`about`) | - |
| `system-controls` | System Controls | `system-controls` | experimental | SystemControls (`system-controls`) | - |
| `gallery` | Gallery | `gallery` | experimental | Gallery (`gallery`) | canvas, floating-ui, menubar-charts, notch, tutorial, waveform |
| `canvas-showcase` | Canvas Showcase | `canvas-showcase` | supported | CanvasShowcase (`canvas-showcase`) | canvas |
| `infinite-canvas` | Infinite Canvas | `infinite-canvas` | supported | InfiniteCanvas (`infinite-canvas`) | canvas |
| `collab-canvas` | Shared Canvas | `collab-canvas` | supported | MultiuserCanvas (`multiuser-canvas`) | canvas |
| `floating-ui` | Floating UI | `floating-ui` | experimental | FloatingUi (`floating-ui`) | - |
| `image-editor` | Image Editor | `image-editor` | supported | ImageEditor (`image-editor`) | canvas |
| `microphone` | Microphone | `microphone` | supported | Microphone (`microphone`) | audio, waveform |
| `audio` | Audio | `audio` | supported | Audio (`audio`) | waveform |
| `analytics` | Analytics | `analytics` | experimental | Analytics (`analytics`) | - |
| `music` | Music | `music` | supported | Music (`music`) | - |
| `sign-in` | Sign In | `sign-in` | standard | SignIn (`sign-in`) | auth-core, auth-social, gpui-form |
| `desktop-widgets` | Desktop Widgets | `desktop-widgets` | experimental | DesktopWidgets (`desktop-widgets`) | floating-ui, menubar-charts, system-controls, tutorial |
| `wgpu` | WGPU | `wgpu` | experimental | Wgpu (`wgpu`) | - |
| `shader-canvas` | Shader Canvas | `shader-canvas` | experimental | ShaderCanvas (`shader-canvas`) | canvas, wgpu |
| `model-viewer` | Model Viewer | `model-viewer` | experimental | ModelViewer (`model-viewer`) | wgpu |
| `canvas` | Canvas element | `canvas` | supported | - | - |
| `waveform` | Waveform | `waveform` | supported | - | - |
| `locale-zh` | Simplified Chinese locale | `locale-zh` | standard | - | - |
| `auth-social` | Social auth providers | `auth-social` | supported | - | auth-core |
| `updater` | Updater | `updater` | supported | - | notifications |
| `platform-pack` | Platform pack (tray and deep links) | `platform-pack` | supported | - | - |
| `telemetry-otlp` | Telemetry OTLP export | `otlp` | supported | - | - |
| `devtools` | Element inspector devtools | `devtools` | supported | - | - |
| `storage-sqlite` | Storage (SQLite and OPFS) | `storage-sqlite` | standard | - | - |
| `auth-core` | Auth core (gpui-auth) | `auth-core` | standard | - | - |
| `gpui-form` | gpui-form | `gpui-form` | standard | - | - |
| `gpui-query` | gpui-query | `gpui-query` | standard | - | - |
| `notch` | Notch floater | `notch` | experimental | - | floating-ui |
| `menubar-charts` | Menu-bar charts | `menubar-charts` | experimental | - | floating-ui |
| `tutorial` | Guided tour | `tutorial` | supported | - | - |
