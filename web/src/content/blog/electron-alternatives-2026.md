---
title: "Electron alternatives in 2026: 6 frameworks compared"
description: "Tauri, Wails, Flutter, GPUI, Avalonia and .NET MAUI compared as Electron alternatives by language, renderer, platforms and what you must rewrite."
date: 2026-06-05
updated: 2026-12-22
tags: [Electron, alternatives, comparison]
draft: false
---

The closest Electron alternative is Tauri 2: it keeps your HTML, CSS and JavaScript and replaces bundled Chromium with the system webview. Wails does the same with a Go backend. Flutter, Avalonia, .NET MAUI and GPUI drop web technology, so moving to them means rewriting the interface.

| Framework | App language | Rendering | Platforms | Keeps web UI |
|---|---|---|---|---|
| Electron | JavaScript, TypeScript | Bundled Chromium | Windows, macOS, Linux | Yes |
| Tauri 2 | Web frontend, Rust backend | System webview | Windows, macOS, Linux, iOS, Android | Yes |
| Wails 3 | Web frontend, Go backend | System webview | Windows, macOS, Linux | Yes |
| Flutter | Dart | Impeller | Windows, macOS, Linux, iOS, Android, web | No |
| GPUI | Rust | Metal, Direct3D 11 or wgpu | Windows, macOS, Linux, web; iOS experimental | No |
| Avalonia 12 | C# | Its own drawn UI | Windows, macOS, Linux, iOS, Android, WebAssembly | No |
| .NET MAUI | C# | Native controls | Windows, macOS, iOS, Android | No |

## Tauri 2: keep the web frontend

Tauri uses [WebView2 on Windows, WKWebView on macOS and WebKitGTK on Linux](https://v2.tauri.app/reference/webview-versions/). Its docs say a minimal app [can be under 600 KB](https://v2.tauri.app/start/), because no browser engine ships with it. Real apps are larger.

```rust
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

The cost is testing against different engines. A CSS feature or JavaScript API can work in WebView2 and be missing from an older WebKitGTK. For published measurements, see [Tauri vs Electron performance](/blog/tauri-vs-electron-performance/).

**Pick it when** you have a web frontend and can write some Rust.

## Wails: a Go backend

Wails pairs a Go backend with a web frontend in the system webview. Its [README](https://github.com/wailsapp/wails) lists both v2 and v3.0.0 as stable. The webview differences described for Tauri apply here too.

**Pick it when** your team writes Go.

## Flutter: one codebase for mobile and desktop

Flutter draws its own widgets, so an app looks the same on each platform. Since [Flutter 3.47](https://flutter.dev/blog/whats-new-in-flutter-3-47), Impeller is the default renderer on macOS, Windows and Linux.

```dart
class MyWidget extends StatelessWidget {
  const MyWidget({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Hello')),
      body: const Center(child: Text('Hello, Flutter')),
    );
  }
}
```

Its built-in widgets follow Material Design or imitate iOS, so a desktop app needs design work to match Windows or macOS conventions.

**Pick it when** you also ship a mobile app from the same code.

## GPUI: Rust without a webview

[GPUI](https://docs.rs/crate/gpui/0.3.0) is the UI framework behind the Zed editor. Views are Rust code, and it draws through Metal on macOS, Direct3D 11 on Windows and wgpu on Linux. It is licensed under Apache-2.0.

It is pre-1.0, and its README warns that releases can break the API. The [gpui-component](https://docs.rs/crate/gpui-component/1.0.0) crate supplies buttons, inputs, tables, charts and a code editor, but the ecosystem is much smaller than npm.

**Pick it when** you want an all-Rust desktop app and need control over rendering. [Electron vs Tauri vs GPUI](/blog/electron-vs-tauri-vs-gpui/) compares the three architectures.

## Avalonia and .NET MAUI: C# options

[Avalonia 12](https://avaloniaui.net/blog/avalonia-12) draws its own controls and targets Windows, macOS, Linux, iOS, Android and WebAssembly. [.NET MAUI](https://learn.microsoft.com/en-us/dotnet/maui/supported-platforms) wraps native controls on Android, iOS, macOS (through Mac Catalyst) and Windows. Linux is not on its supported list.

**Pick Avalonia when** you need Linux or a consistent look, and **MAUI when** you want Microsoft's framework and native controls.

## How to choose an Electron alternative

1. To keep a web frontend, choose Tauri or Wails, depending on whether the team prefers Rust or Go.
2. To share code with a mobile app, look at Tauri, Flutter or Avalonia.
3. For a C# team, start with Avalonia.
4. For an all-Rust desktop app, compare [the Rust GUI frameworks](/blog/rust-gui-frameworks-comparison-2026/).
5. If your app depends on Chromium behaviour or Node native modules, staying on Electron may cost less than a rewrite.

Build one representative screen in your top choice and measure it on your slowest supported machine before you commit.

## Try GPUI with a template

[GPUI Starter](https://github.com/freeoxide/gpui-starter) is a desktop app template for GPUI. Install the generator and create a project (GPUI Starter pins the toolchain `nightly-2026-10-31`):

```sh
rustup toolchain install nightly-2026-10-31
cargo +nightly-2026-10-31 install --git https://github.com/freeoxide/gpui-starter create-gpui-starter --locked
create-gpui-starter new my-app
cd my-app
cargo +nightly-2026-10-31 run
```

The default `standard` preset has 9 pages, 24 theme files, English and Simplified Chinese through rust-i18n, validated forms, a command launcher and SQLite storage. The tray (`platform-pack`, macOS and Windows) and the updater (`updater`) are opt-in modules. See [Getting started](/docs/getting-started/) and the [CLI reference](/docs/cli/).
