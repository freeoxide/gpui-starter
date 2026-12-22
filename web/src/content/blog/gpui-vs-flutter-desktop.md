---
title: "GPUI vs Flutter for desktop apps: Rust or Dart?"
description: "Compare GPUI and Flutter for desktop apps: Rust and Dart, rendering, platform support, hot reload, list code, components, and when to choose each framework."
date: 2026-06-05
updated: 2026-12-22
tags: [GPUI, Flutter, comparison]
draft: false
---

Choose Flutter if you need mobile and desktop from one codebase, or want a large set of ready-made widgets. Choose GPUI if you are building a desktop app in Rust with custom drawing or heavy text. Both draw their own interface instead of using each platform's standard controls.

## GPUI and Flutter compared

| | GPUI 0.3.0 | Flutter |
|---|---|---|
| Language | Rust | Dart |
| macOS, Windows, Linux | Yes | [Yes](https://docs.flutter.dev/platform-integration/desktop) |
| iOS and Android | iOS experimental | Yes |
| Web | Yes, through WebAssembly | Yes |
| Desktop renderer | Metal, DirectX 11 or wgpu | [Impeller by default since 3.47](https://docs.flutter.dev/perf/impeller) |
| Components | gpui-kit or your own | Material and Cupertino widgets included |
| Hot reload | Optional feature | Built in |
| License | Apache-2.0 | BSD-3-Clause |
| Stability | Pre-1.0 | Stable releases |

GPUI is the Apache-2.0 Rust UI framework behind the Zed editor and Delta. Version [0.3.0](https://crates.io/crates/gpui) reached crates.io on December 9, 2026. The [README](https://github.com/zed-industries/gpui/blob/main/README.md) lists macOS, Windows, Linux and WebAssembly, with experimental iOS support, and warns that pre-1.0 releases can include breaking API changes. It draws through Metal on macOS, DirectX 11 on Windows, and wgpu on Linux and the web.

## Rust and Dart

Rust frees memory through ownership and has no garbage collector. The compiler also rejects unsynchronized sharing of mutable data between threads in safe code. The cost is a steeper learning curve and longer compile times.

Dart is garbage-collected and has a [sound static type system](https://dart.dev/language/type-system). Concurrent work runs in [isolates](https://dart.dev/language/isolates), which do not share memory and communicate through messages.

The lack of a garbage collector removes one source of pauses in GPUI apps. It does not guarantee smooth frames, because slow rendering code or blocking work can still delay them.

## Rendering and state updates

Flutter builds widgets, which describe the interface, and keeps longer-lived element and render objects behind them. Calling `setState` or notifying a listener rebuilds the affected widgets. The [architecture overview](https://docs.flutter.dev/resources/architectural-overview) explains these layers.

A GPUI view stores state in a Rust struct and builds an element tree when it renders. Calling `cx.notify()` requests another render. A view embedded with `.cached(style)` can reuse its previous frame until it is notified.

I found no current primary-source benchmark that runs the same desktop app in both frameworks. GPUI states a 120 fps design goal, which is not a measured comparison. Profile a prototype on the slowest computer you support.

## Building a long list

Both frameworks can build only the visible rows. In GPUI, use `uniform_list` when every row has the same height:

```rust
use gpui::{Context, IntoElement, Render, Window, div, prelude::*, uniform_list};

struct ItemList {
    items: Vec<String>,
}

impl Render for ItemList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            uniform_list(
                "items",
                self.items.len(),
                cx.processor(|this, range: std::ops::Range<usize>, _, _| {
                    range
                        .map(|ix| div().id(ix).px_3().py_2().child(this.items[ix].clone()))
                        .collect::<Vec<_>>()
                }),
            )
            .h_full(),
        )
    }
}
```

In Flutter, use `ListView.builder`:

```dart
import 'package:flutter/material.dart';

class ItemList extends StatelessWidget {
  const ItemList({super.key, required this.items});

  final List<String> items;

  @override
  Widget build(BuildContext context) {
    return ListView.builder(
      itemCount: items.length,
      itemBuilder: (context, index) => ListTile(title: Text(items[index])),
    );
  }
}
```

## Hot reload and tools

Flutter's [hot reload](https://docs.flutter.dev/tools/hot-reload) updates a running app and preserves its state. Flutter DevTools includes a widget inspector, performance view and memory view.

GPUI's `hot-reload` feature works when the app runs under `dx serve --hot-patch`. An element inspector is available in debug builds or with the `inspector` feature. Testing, formatting and linting use the normal Cargo tools.

## Components and native APIs

Flutter includes a large widget catalog, and [pub.dev](https://pub.dev/) lists community packages. Check that a package supports your desktop platforms, because some target only mobile. Native code can connect through [platform channels](https://docs.flutter.dev/platform-integration/platform-channels) or Dart FFI.

GPUI's core has layout, text and input primitives. [gpui-kit](https://github.com/longbridge/gpui-kit) adds components such as buttons, tables, dialogs and date pickers. A GPUI app can call Rust crates and operating system bindings directly.

## When to choose Flutter

- You need Android or iOS as well as desktop.
- The team knows Dart, or prefers a garbage-collected language.
- Fast interface iteration and ready-made widgets matter most.

## When to choose GPUI

- The app is for desktop, and its core logic is in Rust.
- You are building an editor, data viewer or other custom-drawn tool.
- You want direct access to Rust libraries without a language bridge.
- You can handle breaking changes before version 1.0.

To try GPUI, start with [gpui-starter](/docs/getting-started/), a template with navigation, themes, translations, form validation and SQLite. For more background, read [building desktop apps with Rust and GPUI](/blog/building-desktop-apps-rust-gpui/).
