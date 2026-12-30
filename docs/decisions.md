# Decisions and known limits

Choices the code cannot explain, and behaviour nobody has tested on real hardware. Add an entry only when a reader would otherwise repeat the work or undo the choice.

## Rejected options

| Area | Choice | Rejected, and why |
| --- | --- | --- |
| Modules | Pages stay in the root crate behind a cfg-gated table in `src/shell/page.rs`. | One crate per module splits the public API and duplicates locales and assets. A runtime registry (`inventory`, `linkme`) fails on wasm constructors and registration order. |
| Desktop widgets | Widgets are GPUI windows, or layer-shell surfaces on Wayland. | WidgetKit, the Windows widget board, KDE plasmoids and GNOME extensions render their own UI, so GPUI output cannot appear in them. |
| Shared canvas | Last write wins per shape, on a `(lamport, origin)` version. | A CRDT. Only two edits to the same shape can conflict, and the demo does not need both to survive. |
| Embedded wgpu | Frames are read back to the CPU and drawn as a `RenderImage`. | A shared GPU surface. GPUI keeps its renderer and wgpu instance private. |
| Notch widgets | Battery and now-playing are labelled mocks. | Real now-playing needs Apple's private MediaRemote API. |
| Windows installer | Inno Setup, which the `windows-2025` runner preinstalls. | MSIX cannot be installed unsigned. |
| Notifications | One app icon for every notification. | Per-notification icons need a separate path in each backend, and no feature sends one. |

## Known limits

- **Shared canvas:** rejoining replaces the local document with the server snapshot. Shapes drawn while disconnected are lost.
- **Shared canvas on Linux:** `rust_socketio` depends on `native-tls`, so the `collab-canvas` feature needs OpenSSL headers to build.
- **Canvas:** the engine exposes no accessibility nodes, so canvas and shader content is invisible to assistive technology.
- **Image editor:** `bake.rs` rasterizes exports and the canvas path renderer draws the preview. The two are not pixel-identical.
- **Image editor:** Save As picks the format from the extension and writes PNG for anything except `.jpg` and `.jpeg`.
- **Audio:** volume changes are not ramped, so a change during playback can click.
- **Audio:** the engine keeps the decoded source next to the device-rate buffer, so a long file uses about twice its PCM size.
- **Audio and microphone:** output devices are matched by display name. The microphone list refreshes at startup and on Refresh, not when a device is plugged in.
- **Menu-bar charts:** the popover closes on a second tray click, Escape or its close button. An outside click does not close it.
- **Menu-bar charts:** the popover is placed with the main window's scale factor, so it can be offset on displays with mixed DPI.
- **macOS floating windows:** turning always-on-top on after a window opens changes its level only. The window still takes focus on click.
- **Linux tray:** there is none. `tray-icon` needs a GTK event loop, which GPUI does not run.
- **Accessibility:** title bar window buttons and panel resize handles have no roles, and checked menu items do not report their state. The gaps are in gpui-component and gpui.
- **Accessibility:** Tab does not reach sidebar items. A tab stop on the wrapper would change how mouse clicks move focus.
- **Accessibility:** form labels are not linked to inputs. Each input carries its own `aria_label`.
- **Digit shortcuts:** `secondary-1` to `secondary-9` follow the order of `Page::all()`. Add new pages at the end.

## Release and packaging limits

- Release builds bake in an update URL but do not enable `updater`. Either enable the feature in the release build or drop the URL.
- On Windows an update swap would fail. `rename_binary` in `src/services/updater/apply.rs` renames onto the running exe, which Windows refuses. Windows does allow renaming the running exe first. See [packaging/windows/README.md](../packaging/windows/README.md).
- CI never runs `scripts/gen-icons.sh`, and its real-tool path is untested. Releases use the committed icon files.
- Flathub needs a different app id. Renaming `com.gpui-starter.app` is a project decision, not a packaging detail.
- `resources/com.gpui-starter.app.metainfo.xml` has no screenshots. Flathub expects them.
- The `linux-native` keyring backend (kernel keyutils) has not been checked inside the Flatpak sandbox.
- Snap is not built.
- winget is not submitted. The steps are in [packaging/windows/README.md](../packaging/windows/README.md).
- The AppImage update information points at the `hmziqagent` fork's latest release. Override `APPIMAGE_UPDATE_INFORMATION` if releases move.
- The glibc floor is the ubuntu-24.04 host's glibc 2.39. Lowering it needs a different build host.
- The Inno `AppPublisherURL` and support URL point at `freeoxide/gpui-starter`, but releases run from the fork.

## Not tested on real hardware

- Widget click-through on Windows, and on GNOME Wayland, where Mutter may ignore an empty input region.
- The WebGL and GL wgpu backends with the particle demo, which reads a storage buffer in the vertex stage.
- GitHub token revocation for a public client, which sends an empty secret.
- The command palette opening on top of a running tutorial.
- The zh-CN sign-in and account strings, which no native speaker has reviewed.
