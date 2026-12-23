---
title: "GPUI vs Expo Exact: Rust UI frameworks compared"
description: "Expo Exact compiles its Contract language to web, mobile and desktop hosts. GPUI is a Rust renderer for desktop and web. Status, platforms, code and trade-offs."
date: 2026-12-06T10:00:00Z
updated: 2026-12-22
tags: [Rust, GPUI, comparison, Expo, Exact]
draft: false
---

Choose Expo Exact to experiment with one app across the web, iOS and Android, using native controls on Apple platforms and the DOM on the web. Choose GPUI for a Rust desktop app that needs a versioned crate and a production track record. Exact is an early preview that you build from source.

This page describes both projects as of December 22, 2026. Exact changes daily, so pin a commit before relying on any detail here.

## What Expo Exact is

[Exact](https://github.com/expo/exact) is an MIT-licensed framework from Expo, written in Rust. You write the interface, state and data flow in Contract, a typed, indentation-based language. Ordinary logic goes in TypeScript, and hotspots or native bindings go in Rust.

The current code is Exact 3. Exact 2 is archived under the [`exact2-final` release](https://github.com/expo/exact/releases/tag/exact2-final) of December 15, 2026, and the two versions have separate Git histories. Articles from November 2026 describe Exact 2, and the current compiler [refuses some of its syntax](https://exact.expo.dev/docs/learn/contract-for-humans).

Exact has no packaged release for version 3. The [README](https://github.com/expo/exact/blob/main/README.md) has you clone the repository, then install the `exact` command with Bun and Cargo.

## What GPUI is

GPUI is the Apache-2.0 Rust UI framework behind the Zed editor and Delta. Version [0.3.0](https://crates.io/crates/gpui) reached crates.io on December 9, 2026. The [README](https://github.com/zed-industries/gpui/blob/main/README.md) lists macOS, Windows, Linux and WebAssembly, with experimental iOS support, and warns that pre-1.0 releases can include breaking API changes. It draws through Metal on macOS, DirectX 11 on Windows, and wgpu on Linux and the web.

GPUI has no separate UI language and no native control layer. Views are Rust types, and components come from libraries such as [gpui-kit](https://github.com/longbridge/gpui-kit).

## Platform support

Exact's [platform guide](https://exact.expo.dev/docs/platforms) rates each host separately:

| Platform | Expo Exact | GPUI 0.3.0 |
|---|---|---|
| Web | Most mature; uses the DOM | Supported through WebAssembly and a canvas |
| iOS | Most mature; UIKit | Experimental |
| macOS | AppKit, Apple silicon, active bring-up | Supported |
| Android | Ready to try | Not listed |
| Windows | Preview, x64, no packager | Supported |
| Linux | Alpha, x86-64, GTK 4 | Supported |
| Terminal | Ready to try | Not listed |

The desktop gaps matter for this comparison. The [Windows preview](https://exact.expo.dev/docs/platforms/windows) draws with a CPU painter and does not yet run text fields, images or TypeScript functions. The [Linux alpha](https://exact.expo.dev/docs/platforms/linux) refuses animations and radio buttons. On [Android](https://exact.expo.dev/docs/platforms/android), checkboxes, switches and sliders do not appear yet.

## Counter example in Contract and Rust

This Contract component comes from Exact's [testing guide](https://exact.expo.dev/docs/learn/testing):

```text
component Counter:
  state count = 1 persist
  action increment:
    count = count + 1
  action reset:
    count = 1
  view:
    column:
      text(`${count}`, testId="count")
      button("Add one", press=increment, testId="increment")
      button("Reset", press=reset, disabled=count == 1, testId="reset")
```

A GPUI counter with only the increment action, using a gpui-kit button:

```rust
use gpui_kit::component::button::*;
use gpui_kit::*;

struct Counter {
    count: usize,
}

impl Render for Counter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .child(format!("Count: {}", self.count))
            .child(
                Button::new("increment")
                    .primary()
                    .label("Add one")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
    }
}
```

Contract tracks which values a view reads. In GPUI you change a Rust struct and call `cx.notify()` to request a new render.

## Testing and agent tooling

Exact includes agent tooling in its CLI. [`exact open`](https://exact.expo.dev/docs/agents) starts a session that commands can drive with `press`, `type`, `scroll` and `clock`, then inspect with `show` and `why`. `exact test` runs written tests and `exact verify` walks the app's screens and requests.

GPUI provides a Rust test harness behind its `test-support` feature. It has no equivalent command for driving any app from a shell. gpui-kit 1.0 adds a debug-only `driver` feature for scripted input and screenshots.

## Performance evidence

I found no published benchmark that runs the same app in Exact 3 and GPUI.

Charlie Cheever's [preview post](https://ccheever.expo.app/) says that Ink, GPUI and egui perform about the same for users, and that Ink starts faster but uses more GPU and peak memory. It gives no workload or hardware. Ink was the painter described for Linux and Windows in that preview; the current guides describe GTK 4 on Linux and a CPU painter on Windows.

An [independent test by Kazutoyo](https://rnw.kazutoyo.jp/en/posts/expo-exact-first-impression/) built one weather app three ways on iOS. It predates Exact 3 and does not include GPUI:

| Build | Compressed IPA | Time to first UI, iPhone 14 |
|---|---|---|
| SwiftUI | 0.25 MB | 333 ms |
| Exact | 11.7 MB | 350 ms |
| Expo SDK 58 | 19.0 MB | 333 ms |

## Which one to choose

Choose Exact if:

- the web, iOS and Android matter more than Windows and Linux
- you want platform controls on Apple devices
- you can build from a checkout and absorb frequent changes

Choose GPUI if:

- the product is a desktop app and the team writes Rust
- you need Windows and Linux beyond preview or alpha quality
- you want custom drawing through one framework

For a production mobile app today, consider Expo with React Native instead of either.

To start on the GPUI side, see [getting started with gpui-starter](/docs/getting-started/) and its [architecture](/docs/architecture/). [GPUI vs One](/blog/gpui-vs-oneframework/) covers another cross-platform framework with native controls.
