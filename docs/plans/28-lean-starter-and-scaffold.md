# 28 - Modular starter, add/remove generator, and demo wrappers

Status: proposed and decided. This replaces the earlier draft in this file.
The planning round is recorded in section 13; product decisions are in
section 11. Implementation starts at Phase 0.

## 1. Goal

Keep the current kit, but make its default build lean, its features toggleable,
and its modules addable later from the TUI. `demo/full` remains the
all-features showcase; `demo/simple` remains the minimal example; the release
stays the lean starter.

The concrete outcomes:

- `cargo run` at the root boots a useful starter, not the 137k-line showcase.
- `cargo run -p gpui-starter-full` boots today's 25-page app.
- `cargo run -p gpui-starter-simple` boots a 4-page app.
- `create-gpui-starter add music` / `add canvas` / `add collab-canvas` writes
  the same module code the showcase runs into a generated project.
- Music has a screen-local player; no global now-playing bar.
- Error handling and i18n ship by default.

## 2. What changed from the previous draft

The previous draft moved the current app to `demo/full`, wrote a new starter
from scratch, deferred `add`, and treated music/canvas/collab as demo-only.
That contradicted the user's direction. This plan reverses those choices:

| Previous draft | This plan |
|---|---|
| Move 137k lines to `demo/full` | Keep code in place; `demo/full` is a thin all-features wrapper |
| New starter rewrite | Modularize the existing kit |
| No `add` in v1 | `add`/`remove` are the point |
| Music/canvas/collab demo-only | Addable modules, same code as the showcase |
| i18n optional | i18n core/default |
| Error playground demo-only | Error handling and playground core |
| Global music bar accepted | Music page owns its transport |

## 3. Verified current state

| Fact | Evidence |
|---|---|
| Root app is ~137k Rust lines | `src/features` 45.8k, `src/gallery` 45.2k, `src/services` 21.6k, `src/ui` 11.9k |
| Page coupling is one table plus eager construction | `src/shell/page.rs:5-31` (25 variants, five matches); `src/shell/root/app_root/state.rs:73-106` (25 fields) |
| Music bar is global | `state.rs:47,50,104`; `render.rs:294`; `music/mod.rs:23-49` |
| Music does not use real audio | `music/engine.rs` is a simulated tick; no `cpal`/`services/audio` import |
| Error handling is layered | `foundation/errors.rs`, `services/error_surface.rs`, `render_error.rs`, `error_playground/` |
| i18n is load-bearing | `src/lib.rs:25-27` crate-root `rust_i18n!`; gpui-form derive emits `crate::_rust_i18n_t!` |
| Heavy deps are unconditional | `wgpu`, `cpal`, `symphonia`, `hound`, `rtrb`, `rustfft`, `rust_socketio`, tree-sitter, `collab-protocol` |
| Collab is separable | `collab-protocol` 267 prod lines; `collab-server` 142 prod lines; only `multiuser_canvas` imports protocol |
| Canvas is a library with several consumers | `ui/canvas` 2.4k prod lines; used by infinite canvas, collab, image editor, shaders, gallery |
| CI has 10 jobs, all root-scoped | `.github/workflows/ci.yml`; no workspace-wide test |
| Release and wasm assume the root package | `release.yml`, `pr-builds.yml`, `wasm/build.sh`, packaging scripts |

## 4. Architecture

### 4.1 Modular monolith in place

One root library crate keeps the module code at today's paths. Modules are
enabled with Cargo features. There is no crate-per-module extraction, no
generated root app, and no `modules/` duplicate tree.

```text
Cargo.toml                  workspace + package gpui-starter (lib + lean bin)
src/                        core + modules, unchanged paths
  shell/                    title bar, sidebar, status bar, route, lazy AppRoot
  features/pages/           home, settings, about, error_playground (core)
                            form, sign_in, notifications, diagnostics, query (standard)
                            infinite_canvas, multiuser_canvas, music, audio,
                            microphone, image_editor, gallery (features)
  services/                 core services; optional audio/microphone/auth/etc.
  ui/                       widgets; canvas/waveform/floating behind features
  gallery/                  behind gallery feature
  app/                      init, module-init hook, assets, theme, locale
  state/                    config core + opaque module state
  platform/                 core platform; tray/notifications optional
modules.toml                module manifest: files, features, deps, pages,
                            locales, assets, requires, conflicts, server
demo/
  full/                     gpui-starter-full: thin all-features wrapper
  simple/                   gpui-starter-simple: thin minimal wrapper
  collab-protocol/          moved from root
  collab-server/            moved from root
tools/create-gpui-starter/  own workspace; embeds root source + manifest
crates/gpui-auth/           shared auth crate
wasm/                       starter/lean harness; full build via --all-features
```

`demo/full` and `demo/simple` are root workspace members with a path
dependency on the root lib, but `default-members = ["."]` keeps them out of a
plain root build. They contain a `main.rs` and a README, not page code. The app
code lives once in the root.

The root workspace includes the root package, `crates/gpui-auth`, the two
collab crates under `demo/`, and the two demo wrappers. The generator is a
separate workspace. CI builds each package in its own invocation so feature
unification cannot turn the starter into the full app.

### 4.2 Page composition

The root build has three feature groups:

- `minimal`: Home, Settings, About, Error Playground.
- `standard` (default): minimal plus Form, Sign In, Notifications, Diagnostics,
  Query Playground.
- `full`: all 25 pages and the heavy stacks. `full` includes `standard`.

`Page` keeps all 25 variants for serde config compatibility. `Page::all()`
returns one of three static arrays by cfg. `create_page(page, window, cx) ->
Option<AnyView>` has core arms, standard arms under `feature = "standard"`, and
full-only arms under `feature = "full"`; the fallback is `None`. AppRoot builds
a `HashMap<Page, AnyView>` from `Page::all()` and falls back to Home when a
saved or deep-linked page is disabled.

The root does not need 21 per-page Cargo features. The generator is different:
it copies only the selected module files and renders a pruned `Page` enum,
`create_page`, and Cargo.toml with no cfg. One `modules.toml` drives both the
generator's file/dep/locale selection and the QA claim walk.

Config compatibility:

- `Page` keeps all 25 variants in the root build, so old `active_route` values
  still deserialize.
- A deep link or saved route for a disabled page resolves to Home.
- Generated projects get a pruned enum, so their deep-link parser rejects
  removed hosts.

`modules.toml` is validated when the generator loads it: every page row has a
host and variant, duplicate features/hosts/commands/locale keys/migration
versions are errors, every `requires` resolves, and generation claims every
file once.

### 4.3 Why not the alternatives

- **Crate-per-module**: makes ~920 `pub(crate)` items public API, splits the
  crate-root i18n macro and rust-embed assets per crate, and adds 3-6 weeks of
  extraction. Rejected for v1.
- **Generator-owned `modules/` as the source of truth**: the showcase becomes
  rendered output; contributors debug generated code; every feature change
  needs a render. Rejected. The generator is a renderer over the real source.
- **Runtime registry / inventory / linkme**: wasm ctors, dead-strip, duplicate
  hosts, and registration order are runtime failures. Rejected. The generated
  static table keeps compile-time exhaustiveness.
- **New starter rewrite**: throws away the kit the user wants to keep. Rejected.

### 4.4 Feature unification

The lean claim must be measured, not assumed:

- CI builds the root with `--no-default-features`, default features, and
  `--all-features` in separate cargo invocations.
- `demo/full` and `demo/simple` are separate workspaces, built separately.
- `cargo tree -p gpui-starter --no-default-features` must not contain direct
  `cpal`, `symphonia`, `hound`, `rust_socketio`, `rusqlite`, tree-sitter, or
  `collab-protocol`. A transitive `wgpu` from `gpui-pre-linux` is unavoidable
  on Linux and is allowlisted by exact chain; the app must not depend on
  `wgpu` directly in the lean build.
- `cargo tree -p gpui-starter` (default standard) must not contain the
  addable-only stacks.
- `cargo tree -p gpui-starter --all-features` is the showcase tree; it may.

`AGENTS.md`, `justfile`, and CI stop using `--workspace --all-features` as the
universal gate; they use per-package invocations so feature unification cannot
hide a missing dependency.

## 5. Core, standard, and addable modules

### 5.1 Core (always on)

Pages: Home, Settings, About, Error Playground.

Services: shell, route, config, logging, i18n (crate-root catalog), error
types, error surface, panic hook, render-error boundary, command palette,
tasks, undo, accessibility, connectivity, tokio runtime, diagnostics
mechanism, capability registry, curated font/icon subset, four themes.

Error Playground and the render-error boundary are core because the starter
must show how errors are handled. The playground may be gated to Diagnostics
only if the minimal budget fails; default is core.

### 5.2 Standard (root default, shipped starter)

Adds Form, Sign In, Notifications, Diagnostics, Query Playground.

Services/deps: `gpui-form`, `gpui-query`, `gpui-auth` mock provider, session,
secure storage, SQLite/OPFS storage, notifications, local telemetry,
`zh-CN` locale, full font/icon packs.

This is the release starter: useful on day one, still far below the showcase.

### 5.3 All 25 page modules are addable

Every page has a manifest and can be added or removed, except the four core
pages, which are locked. Confidence tiers keep the QA surface bounded:

| Tier | Pages | Generator behavior | QA |
|---|---|---|---|
| Core | Home, Settings, About, Error Playground | locked; cannot remove | every preset |
| Standard | Form, Sign In, Notifications, Diagnostics, Query Playground | default-on in the root starter; removable | M2 + single-remove |
| Supported add | Query DevTools, Canvas Showcase, Infinite Canvas, Shared Canvas, Image Editor, Microphone, Audio, Music | `add`/ `remove`, full tests | M5/M6/M7 |
| Experimental add | Gallery, Analytics, System Controls, Floating UI, Desktop Widgets, Wgpu, Shader Canvas, Model Viewer | `add`/ `remove` with a warning; may ship reduced sections | nightly single-add/remove |

That is 4 + 5 + 8 + 8 = 25. Every non-core page can be removed and re-added.
The full preset and `demo/full` enable all 25.

Non-page modules also have manifests: `canvas` (the element library),
`waveform`, `locale-zh`, `auth-social`, `updater`, `platform-pack`,
`telemetry-otlp`, and `devtools`. They are added as dependencies of pages or
as explicit feature modules; they do not get their own sidebar entry.

Heavy modules:

- `collab-canvas` vendors `collab-protocol` and `collab-server` plus a just
  recipe; it requires `canvas`. The app compiles and opens in demo mode with
  the server down; wasm uses fake peers.
- `music` owns its page-local engine/transport and has no audio dependency.
  Playback is simulated; `add audio` is the real playback stack.
- `audio` owns `services/audio` and `ui/waveform`; `microphone` requires both.
  `cpal` stays native-only; wasm decodes/peaks but reports output unsupported.
- `gallery` is the heaviest experimental add. It may ship a reduced section set
  when its showcase-only dependencies are absent; the TUI warns and the
  manifest lists the pruned sections.

### 5.4 Experimental modules

Experimental add modules are still real add/remove modules, not copy-directory
docs. They carry a TUI warning because they pull a second platform/GPU stack,
depend on demo fixtures, or have a cross-screen overlay. Their manifests are
the same schema; their QA lane is nightly single-add/remove plus a curated
combination, not every preset.

If an experimental module cannot be expressed with its own manifest and
removal recipe without more than two non-mechanical seam files, it is not
shipped in v1. That is the honest limit, not a silent downgrade.

### 5.5 i18n

- The i18n system is core. `rust_i18n::i18n!("locales", fallback = "en")`
  stays at the crate root; no feature gates it.
- Every UI string goes through `localize`/`t!`. Raw UI literals are limited to
  logs, hosts, asset paths, and fixtures; `qa_localization` enforces the
  allowlist.
- Minimal generated projects ship `en.yml` only. `zh-CN` is an optional locale
  pack; missing keys fall back per key. The root standard starter ships both.
- Module locale keys are prefixed by module. Duplicate keys are generation
  errors, never silent overwrites. Removal prunes the module's keys.

### 5.6 Error handling

Core ships: `AppError` categories/severity, error surface with
Retry/OpenSettings/Dismiss, scrubbed context, panic hook, render-error boundary,
render-error page, Error Playground, crash marker. Minimal uses in-memory error
records; standard persists them.

Modules may add `report` sites, Diagnostics rows, and playground sections.
They may not replace the panic hook or bypass the boundary.

## 6. Music and global UI

### 6.1 Music becomes screen-local

Current surface: `MusicPlayerGlobal`, `music::init` returning `(MusicPage,
NowPlayingBar)`, AppRoot fields at `state.rs:47,50,104`, bar rendered at
`render.rs:294`. There are no music commands, tray items, status-bar reads, or
persisted playback fields; `player(cx)` has no production caller.

Change:

- Delete `MusicPlayerGlobal`, `player()`, and the two-entity `init`.
- `MusicPage::new` creates its own `PlayerEngine`, then a page-local
  `NowPlayingBar` child at the bottom of the Music page.
- Delete `now_playing_bar` from AppRoot and the render child.
- Keep element ids (`now-playing-bar`, `npb-*`) and bar behavior.
- Playback continues off-page because AppRoot caches the page entity; document
  the silent off-page behavior. Pause-on-leave is a product decision, not a
  requirement.
- No shell/status-bar changes; music was never there.

### 6.2 Global UI rule

AppRoot mounts only:

- app-wide chrome: title bar, sidebar, status bar;
- generic hosts: floating-window host, tutorial overlay when its module is on;
- cached page entities;
- the render-error boundary.

No feature gets a named AppRoot field or a root-stack child. A feature's
controls and transport live in its page. A module that needs an overlay uses a
generic host or its own OS window/command.

Apply the rule now to:

- **Floating UI**: `PalettePanelHost` moves into `FloatingUiPage`; the session
  may stay a service/global handle, but the panels render only on that screen.
- **Tutorial**: stays global because it spotlights and navigates across screens.
  `tutorial::target()` becomes a no-op when the module is disabled.
- **Notifications**: inbox page is standard; toasts remain a service; no
  AppRoot field exists.
- **Command palette, error boundary, status bar, title bar**: stay global.
- **Tray/menus**: items dispatch commands; removing a module removes its
  command, not a hardcoded tray branch.

Acceptance: grep for `NowPlayingBar`, `now_playing_bar`, `MusicPlayerGlobal`,
and `music::player` in `src/shell` is empty; non-Music pages render no
transport node; the error boundary still replaces any page.

## 7. Module manifest and generator

### 7.1 `modules.toml`

One manifest at the repo root, read by the wiring generator, the scaffold
generator, and QA. Per module:

```toml
[module.music]
label = "Music player"
feature = "music"
tier = "supported"                # core | standard | supported | experimental
order = 40
files = ["src/features/pages/music/**"]
deps = []                         # pin names, never inline revs
requires = []
conflicts = []
platforms = ["any"]
pages = [{ variant = "Music", host = "music", title = "Music", title_key = "nav_music",
           icon = "Play", ctor = "MusicPage::new(window, cx)" }]
commands = []
locales = ["music_*", "nav_music"]
assets = []
migrations = []
server = {}                       # collab: crate/recipe/port
tests = ["src/features/pages/music/**"]
```

Collab adds `server = { crate = "collab-server", recipe = "cargo run -p collab-server", port = 3001 }`
and `requires = ["canvas"]`. Gallery marks `experimental = true`.

Generator manifest validation checks duplicate features, page variants,
hosts, title keys, commands, and migration versions, self-requires, and
that every `requires` resolves. Rendering additionally errors on duplicate
file claims among selected modules and on unknown dependency pins for
selected modules.

### 7.2 Generated wiring

`just gen-wiring` renders `page.rs`, `registry.rs`, `command_table.rs`,
`module_init.rs`, and the icon union from `modules.toml`. The root files are
checked in; CI regenerates and diffs them. Contributors edit the manifest and
module code, not the generated files.

The root wiring keeps `#[cfg(feature = "...")]` on module rows so one binary
supports minimal/standard/full. Generated projects get the same files with
only selected rows and no cfg. This is the one mechanism for both.

`AppRoot` lazy cache and `create_page` are the only shell changes. Sidebar,
shortcuts, deep links, wasm hash routing, and status titles read
`Page::all()`/`Page::host()`, so they need no module-specific edits.

### 7.3 Generator: `create-gpui-starter`

Commands:

```sh
create-gpui-starter new <name> --preset minimal|standard|full [--yes]
create-gpui-starter add <module>... [--project <dir>] [--dry-run] [--yes] [--force]
create-gpui-starter remove <module>... [--project <dir>] [--with-dependents] [--dry-run] [--yes] [--force]
create-gpui-starter list [--project <dir>] [--json]
create-gpui-starter status [--project <dir>]
create-gpui-starter regen [--project <dir>]
```

The generator embeds the root `src/`, `assets/`, `locales/`, `themes/`,
`modules.toml`, and `crates/gpui-auth` at build time. It copies selected
module paths and renders pruned wiring, `Cargo.toml`, locales, assets, README,
LICENSE, justfile, and `.create-gpui-starter.json`.

State file:

- schema and generator version, project name/slug/crate/app id;
- resolved module set and requested set;
- SHA-256 for every generated/module/vendored file, tagged by owner;
- no timestamps, so add-then-remove is byte-identical.

Add/remove are transactions:

1. Read state, verify hashes. A modified file that the operation would touch
   blocks with exit 3; `--force` discards the edit. Unlisted files are
   user-owned and never touched.
2. Resolve closure/conflicts/platforms. `add` auto-adds requires and records
   them as non-requested. `remove` recomputes the resolved closure from the
   remaining requested set, so auto-added requires disappear when nothing else
   needs them; explicitly requested modules stay. Reverse dependents still
   require `--with-dependents`. Adding a selected module or removing an absent
   one is an idempotent no-op, exit 0, byte-identical.
3. Render to a sibling staging directory; back up affected files; write a
   journal; apply; write state last; delete staging. A killed apply recovers
   on the next run.
4. Print next commands. The generator never builds or starts the app/server.

No three-way merge in v1. Clean generated trees can be re-rendered by a newer
generator; modified trees refuse. Removal keeps SQLite migration rows as
tombstones (the migration runner refuses a database newer than the newest
migration) and never deletes user data. Module config lives in one
`module_state: BTreeMap<String, Value>` core field; removal deletes one entry,
so no dead typed fields.

### 7.4 Heavy-module packaging

- `canvas`: copy `src/ui/canvas/**`; no deps.
- `infinite-canvas`: copy the page; requires canvas.
- `collab-canvas`: copy the page; vendor `collab-protocol/` and
  `collab-server/` at the project root as workspace members; add
  `rust_socketio` for native; add `just collab-server`; default
  `127.0.0.1:3001`; README warns loopback-only, no auth. The app compiles and
  opens in demo mode with the server down; wasm uses fake peers.
- `music`: copy the page with page-local transport; no audio deps.
- `audio`: copy `services/audio/**`, `ui/waveform/**`, and the page; make
  `cpal` native-only, `hound`/`symphonia`/`rtrb`/`rustfft` optional; wasm keeps
  decode/peaks and reports output unsupported.
- `microphone`: copy the page/service; share `cpal`; native-only capture; wasm
  demo signal.
- `image-editor`: copy the page; share `image`.
- `gallery`: copy `src/gallery/**` and its assets; prune sections whose
  showcase-only dependencies are absent; warn about size and grammar deps.

### 7.5 NSH TUI

Route A from the 0.9.0 spike: own `run_app` loop, no QuickJS, exact
`nsh-*=0.9.0` pin, `ratatui-crossterm` host. The TUI adds/removes modules
through the same headless `Plan` the CLI uses. The pilot gate remains:
Windows console, PTY resize, `NO_COLOR`/16-colour, SIGTERM/panic restore,
full-tree writes, headless+PTY CI, and the ~35 MB size sign-off. Fallback is
the same wizard on ratatui + crossterm.

## 8. Migration phases

Each phase merges green on master and is revertable. No directory moves in the
committed sequence except the collab crates.

| Phase | Work | Proof |
|---|---|---|
| 0 | Spikes in `/tmp`: lean `--no-default-features` build; music split; generated page/command table; generator prune. | 4-page app boots with no banned deps; music page-local; table compiles. |
| 1 | Optionalize heavy deps; add module features; make `default = ["standard"]` and `--no-default-features` the 4-page minimal; lazy AppRoot + generated page/command table; music bar page-local; i18n/error core. | `cargo test/clippy -p gpui-starter --no-default-features`; `cargo run --no-default-features` shows 4 pages; `cargo tree` lean gate; all-features still builds. |
| 2 | Complete `modules.toml` + `qa_manifest`; generate wiring for all 25; config migration fixture; e2e tests iterate `Page::all()`. | Generated files regen-diff clean; old 25-page config loads; lean/full tests green. |
| 3 | Global audit: floating panels page-local, tutorial gated, tray/menus through commands; delete `ai_chat`/`streaming`/unused `inventory`. | No feature type outside its module/cfg; grep music bar empty. |
| 4 | Collab crates move to `demo/`; `demo/full` and `demo/simple` wrappers; CI per-package lanes + demo job. | `demo-full` boots 25 pages; `demo-simple` 4; collab server tests; 10 jobs still named. |
| 5 | Generator `new/add/remove/status` + state/hashes/transactions; NSH TUI. | Minimal/standard generated compile; add music/canvas/collab round-trips; PTY flow. |
| 6 | Module proofs: all 21 non-core pages. Core/standard first, then supported add (canvas, collab, music, audio, microphone, image editor), then experimental (gallery, wgpu, floating, system, analytics, model viewer). | Each add-to-minimal compiles; each remove-from-full leaves no files/deps/keys; experimental modules ship reduced sections if needed. |
| 7 | Release/wasm/docs retarget; generate migration-0.2-to-0.3; CHANGELOG/AGENTS/justfile. | 18 assets from lean starter; showcase wasm from `--all-features`; docs build. |

Point of no return: Phase 1 merge, where `cargo run` stops being the full app.
Everything before is additive. Reverting Phase 1 restores the old default.
After Phase 5, generated projects exist and template changes become
compatibility commitments.

Effort: 50-70 engineer-days (10-14 weeks for one person). Phase 1 is 8-12
days; generator is 10-15; supported module proofs 1-2 days each; experimental
modules 2-4 days each. The all-25 catalog is the largest single increase over
the earlier 8-module estimate.

## 9. QA and CI

### 9.1 Matrix

Bounded, no 2^N:

- M1 minimal 4 pages; M2 standard 10; M3 full all features; M4 all-on repo.
- M5 single-add each of the 21 non-core modules to minimal. Supported 8 on
  PR; experimental 8 nightly (check-only).
- M6 single-remove each of the 21 from full (check-only; supported on PR,
  experimental nightly).
- M7 add/remove round-trips (byte-identical, PR).
- M8 curated combos: music, audio, canvas, collab, canvas+collab, music+audio.
- M9 manifest-only pairwise covering array.
- M10 conflicts/duplicates/platform refusal.
- M11 wasm minimal + modules with stubs.
- M12 OS: minimal Linux/Windows/macOS; standard/full Linux.

### 9.2 Lean gates

`cargo tree -p gpui-starter --no-default-features` must exclude `wgpu`, `cpal`,
`symphonia`, `hound`, `rtrb`, `rustfft`, `rust_socketio`, `rusqlite`,
tree-sitter, `collab-protocol`. Default standard excludes the addable-only
stacks. Generated minimal has no demo paths, includes i18n and the error
screen, and has no music bar.

### 9.3 Add/remove tests

- Add each module to minimal; remove each from full; add then remove restores
  bytes (except migration tombstones/state), including pruning auto-added
  requires.
- Duplicate host/command/locale key/migration version refused pre-write.
- Hand-edited generated file blocks with exit 3; `--force` rewrites only owned
  files. User files survive.
- Read-only/disk-full/interrupt mid-apply rolls back byte-identically; journal
  recovery works.
- Collab: add, build with server down, run `just collab-server`, two clients
  sync; remove leaves no protocol/server/recipe.
- Music: add, no `NowPlayingBar` in shell, page-local transport works; remove
  leaves no bar/global.
- i18n: minimal has en; every page key resolves; duplicate keys fail; zh pack
  optional; missing key renders the key.
- Error: playground and boundary in minimal; render panic arms boundary;
  background panic does not.

### 9.4 CI

Root 10 jobs keep their names and move to per-package commands. Add
`Check (minimal)` for `--no-default-features`; add `Demo (full)` for the
wrapper and collab server tests. `generated.yml` runs generator unit/golden,
add/remove offline, generated minimal+standard Linux (PR), full/wasm/OS
nightly. Do not run `cargo --workspace --all-features` as the universal gate.

## 10. Acceptance

- Default root starter boots 9 pages, not 25; minimal 4; demo/full 25.
- Minimal tree has no heavy/demo deps; i18n and error screen present.
- Music transport only on Music; no global bar.
- `create-gpui-starter` adds/removes all 21 non-core page modules; the 8
  experimental ones warn and may ship reduced sections.
- Add/remove is transactional, hash-guarded, idempotent, round-trip byte-clean.
- Collab add writes protocol/server/recipe; app compiles with server down.
- Release ships the lean starter, same 18 formats and binary identity.
- Showcase wasm builds from the all-features root.
- `qa_manifest`, `qa_localization`, lean tree checks, and existing gates green.

## 11. Decisions taken

1. **Addable modules:** all 25 page modules. Four core pages are locked; the
   other 21 are addable. Eight supported adds and eight experimental adds keep
   the tested surface bounded. The full preset enables all 25.
2. **Root default:** standard, 9 pages. The release uses this. Minimal remains
   `--no-default-features`; `demo/simple` uses it.
3. **Collab:** `add collab-canvas` writes the protocol and server crates plus
   the just recipe. The generator never starts the server. Loopback-only and
   unauthenticated by default.
4. **Error Playground:** core/default in minimal and every generated project.
5. **i18n:** system core; generated projects ship `en.yml`; `zh-CN` is an
   optional locale pack. The root standard starter ships both.
6. **Music:** simulated playback in v1; `add audio` is the real playback
   stack. No global now-playing bar.

No product decision remains open. Implementation starts at Phase 0.

## 12. Risks and kill criteria

| Risk | Mitigation / kill |
|---|---|
| Module system becomes a plugin framework | 25 modules are a catalog, not a runtime plugin API; no registration; manifest drift check; experimental tier; a module that needs more than two non-mechanical seams is not shipped |
| `add` into edited projects corrupts work | Pristine-only hash guard; no merge; atomic journal; kill if users need merge |
| Feature unification hides bloat | Per-package builds + `cargo tree` gates; no workspace-all-features claim |
| All-25 QA surface explodes | 8 supported modules on PR; 8 experimental nightly; single-add/remove, not pairwise compiles; curated combos |
| Cfg soup in page/command tables | Generated tables only; if hand-written cfg spreads beyond shell/commands, demote to fewer modules |
| Music/global UI refactor breaks navigation | Page-local tests; off-page playback documented; revert one PR |
| Collab server add is too much | Keep client add; server copy-directory fallback; kill if generated workspace breaks |
| i18n key drift | Key ownership + duplicate/missing gate; no generated raw strings |
| Demo/full wrapper bit-rots | Dedicated CI job; all-features build in the same PR as the wrapper |
| Manifest/catalog grows stale | `qa_manifest` in PR; if no owner, fall back to copy-directory recipes |

## 13. Planning audit (round 2)

Nine briefs were produced under `/tmp/opencode/plans2/`: module architecture,
add/remove lifecycle, music/global UI, feature catalog, module schema/codegen,
heavy modules, refactor sequence, QA, and red team.

Chosen:

- **Modular monolith in place** (01, 07, 09). No wholesale move, no crate
  extraction, no generated root app.
- **In-tree module source + `modules.toml`; generated wiring** (01, 05, 07).
  The generator prunes the same source the showcase runs.
- **Thin `demo/full` and `demo/simple` wrappers** (07). The showcase code stays
  in the root lib behind features.
- **Lazy AppRoot + generated page/command tables** (01, 05, 07). The 25-variant
  enum remains a serde superset in the root; generated projects get a pruned
  enum.
- **Add/remove state, hashes, transactions** (02, 05, 08).
- **Music page-local; floating panels page-local; tutorial/error global** (03).
- **Error/i18n core; en generated, zh optional pack** (04, user).
- **All 25 page modules addable** (user): 4 core locked, 5 standard default-on,
  8 supported add, 8 experimental add. The experimental tier carries warnings
  and nightly QA, but is not a copy-directory-only backdoor.
- **NSH Route A + pilot gate** (04 round 1).

Rejected:

- Core + module crates (01, 09): public API, i18n/asset split, 3-6 weeks.
- Generator-owned `modules/` as the only source (01, 09): showcase becomes
  generated output; contributors debug rendered code.
- Runtime registry/inventory (01, 05, 09): wasm and ordering failures.
- Wholesale move/new starter rewrite (previous draft): discards the kit.
- Add into edited projects / three-way merge (02, 09): unsafe and unnecessary.
- Showcase-only pages excluded from `add` (04, 09): the user chose all 25.
- Error Playground as demo-only (09): the user explicitly wants it core.

The audit's remaining tension is scale, not architecture: all 25 modules means
21 add/remove surfaces. The plan handles it with confidence tiers, single-add/
remove nightly lanes, a curated combination list, and a manifest gate. If an
experimental module cannot meet the two-seam limit, it is not shipped in v1;
the catalog is honest about that instead of pretending every page is equally
cheap.

### TLA+ orphan-state audit

`docs/tla/StarterModules.tla` (native and wasm configs in
`docs/tla/StarterModules.cfg` / `StarterModulesWasm.cfg`) models four
abstract modules (B requires A, C native-only, D locked core)
with files, deps, locales, hosts, commands, assets, pages, servers, one
migration per module, snapshots, force/refusal, and rollback/recovery for
existing projects. `docs/tla/ModuleCatalog.tla` is generated from
`modules.toml` by `scripts/gen-tla-catalog.py` and checks static manifest
tables (closure, conflicts, disjoint hosts/variants/title keys/commands/
locales/assets/servers, migration versions, platform flags) for all 41
modules.

Gates: `./scripts/tla-audit.sh` (catalog drift check, TLC over both starter
configs with coverage checks, TLC over the catalog) and
`./scripts/tla-mutants.sh` (11 mutants). The audit found one real gap:
removing a module that was auto-added as a requirement did not restore the
prior selection. The generator tracks requested versus resolved modules and
re-closes on removal; add-then-remove returns to the prior state (aside from
migration tombstone versions in the state file).

Model limits, stated plainly: the starter spec starts from an existing
core-only project, so `new`, presets, and the wizard (`desired`/cursor) are
not modeled transactionally. File owners collapse `generated`,
`vendored:<module>`, and `tombstone:<module>` into core/module owners;
refusal for those files rests on the Rust tests. Retained migration files on
removal (fallback-mode `tombstone:<module>` files) are not modeled either;
the spec deletes the module's abstract file and tombstones only its wired
migration item. Hashes are booleans, the
journal commit point and multi-step rollback are atomic in the spec, staging
and tmp files are not modeled, and `applyStage` ordering is an abstraction,
not execution order. Platforms are binary (wasm vs native); OS-specific
entries, `!` negations, and `wasm-stub` live only in the catalog flags and
the Rust resolver. In cfg-driven copy mode the generator copies wiring
files as-is and selection rides on Cargo features, which the spec's
derived wired sets do not represent. The catalog is a static one-state
check, not a model of module lifecycles. Deadlock checking is structural:
a transition is always enabled (force-regen in idle, `Fail` while applying,
`Recover` while recovering), so `CHECK_DEADLOCK` cannot fire and liveness
rests on the temporal properties instead.