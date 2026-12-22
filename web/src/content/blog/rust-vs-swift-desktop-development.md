---
title: "Rust vs Swift for desktop apps: which should you use?"
description: "Rust and Swift compared for desktop apps: platform reach, SwiftUI and AppKit against Rust toolkits, memory and data-race safety, tooling and distribution."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, Swift, comparison]
draft: false
---

Use Swift for a Mac app that should look and behave like the rest of macOS. Use Rust if the same desktop app must run on Windows or Linux as well. Both languages run on all three systems, but SwiftUI and AppKit are limited to Apple platforms.

| | Swift | Rust |
|---|---|---|
| Language platforms | Apple platforms, Linux, Windows | macOS, Windows, Linux and more |
| Main UI toolkits | SwiftUI, AppKit (Apple only) | GPUI, iced, egui, Slint, Tauri |
| Memory management | Automatic reference counting | Ownership and borrowing |
| Data-race checks | Compile errors in Swift 6 mode | Compile errors in safe code |
| Native macOS controls | Yes | Not in most toolkits |
| Main tools | Xcode, Swift Package Manager | Cargo, rust-analyzer |

## Platform support

Swift has [official toolchains for macOS, Linux and Windows](https://www.swift.org/platform-support/). SwiftUI and AppKit do not run outside Apple platforms, so a cross-platform Swift app needs a separate UI on each system. Bindings exist, but adoption is thin: The Browser Company's [swift-winui](https://github.com/thebrowsercompany/swift-winui) repository was archived in October 2025.

Several Rust toolkits share one UI codebase across macOS, Windows and Linux. You still need to build, sign and test on each one.

## UI frameworks

SwiftUI gives you standard Mac controls, settings windows, menus and accessibility with little code:

```swift
import SwiftUI

@main
struct MyApp: App {
    var body: some Scene {
        WindowGroup {
            Text("Connected")
                .font(.title)
                .padding()
        }
    }
}
```

When SwiftUI lacks something, you can embed AppKit views.

Rust has no default toolkit. This is a similar view in GPUI, using gpui-kit 1.0:

```rust
use gpui_kit::*;

struct StatusView;

impl Render for StatusView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .p_4()
            .text_xl()
            .font_weight(FontWeight::BOLD)
            .child("Connected")
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| StatusView)
            })
            .detach_and_log_err(cx);
        });
}
```

GPUI draws its own controls, so they will not match macOS exactly or pick up system design changes. The [Rust GUI frameworks comparison](/blog/rust-gui-frameworks-comparison-2026/) covers the alternatives.

## Memory management

Rust checks ownership and borrowing at compile time. Moving a value makes the old name unusable:

```rust
fn append(mut data: Vec<u8>) -> Vec<u8> {
    data.push(42);
    data
}
```

Swift counts references to class instances and copies value types on write:

```swift
func append(_ data: [UInt8]) -> [UInt8] {
    var result = data
    result.append(42)
    return result
}
```

Swift is usually quicker to write. Its common mistake is a retain cycle, fixed with `weak` or `unowned`. Rust asks for more design up front, and its `Rc` and `Arc` types can also form cycles. Both languages check array bounds at run time.

## Concurrency safety

Safe Rust prevents data races through the `Send` and `Sync` traits. Swift now does this too: the [Swift 6 language mode](https://www.swift.org/blog/announcing-swift-6/) reports potential data races as compiler errors. It is opt-in, so projects in an older language mode do not get the same errors.

## Tooling and distribution

Xcode combines the editor, previews, debugger, Instruments, signing and App Store upload. In Rust, Cargo covers building, testing and dependencies, while the editor and profiler are separate choices. Instruments can profile Rust binaries on macOS.

Outside the Mac App Store, both need a Developer ID signature and [notarization](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution). Xcode automates more of it. A Rust project normally scripts `codesign` and `notarytool`, and needs separate Windows and Linux packages. GPUI Starter's `.github/workflows/release.yml` is one example.

## Access to Apple APIs

Swift gets Apple frameworks directly. Rust reaches many of them through the `objc2` crates, but the calls are lower level and Swift-only frameworks need a bridge. If your app centres on CloudKit, widgets or App Intents, use Swift.

## Can you combine them?

Yes. Put shared logic in a Rust library with a C interface or generated bindings, then write the Mac interface in SwiftUI. You get native controls on macOS, at the cost of building another interface for each other platform.

## Which should you choose?

**Choose Swift** for Mac-only apps, Mac App Store products and apps built around Apple frameworks.

**Choose Rust** for one codebase across macOS, Windows and Linux, or for an app with a large systems component and a custom interface.

## Try a cross-platform Rust app

[GPUI Starter](https://github.com/freeoxide/gpui-starter) is a template for GPUI desktop apps. Install the generator and create a project (GPUI Starter pins the toolchain `nightly-2026-10-31`):

```sh
rustup toolchain install nightly-2026-10-31
cargo +nightly-2026-10-31 install --git https://github.com/freeoxide/gpui-starter create-gpui-starter --locked
create-gpui-starter new my-app
cd my-app
cargo +nightly-2026-10-31 run
```

The default `standard` preset has 9 pages, 24 theme files, English and Simplified Chinese through rust-i18n, validated forms, a command launcher and SQLite storage. The tray (`platform-pack`, macOS and Windows) and the updater (`updater`) are opt-in modules. See [Getting started](/docs/getting-started/) and the [CLI reference](/docs/cli/).
