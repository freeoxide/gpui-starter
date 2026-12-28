---
title: "GPUI vs Blood and BloodUI: Rust or Bloodlang GPU UI"
description: "Compare GPUI 0.3 with Blood's built-in pkg/ui and community BloodUI/RaktUI kits on language model, platforms, setup, maturity and ecosystem tradeoffs."
date: 2026-12-28T09:00:00Z
tags: [Rust, GPUI, comparison, Blood]
draft: false
---

If you are shipping a desktop app today with Cargo and crates.io, stick with GPUI. Blood and its UI libraries only make sense if you are experimenting with a pre-alpha language from the same organization behind Rune.

Details checked December 28, 2026.

## What Blood and its UI repos are

[Blood](https://github.com/anomalyco/blood) is an MIT-licensed systems programming language from Anomaly, the org that builds [Rune](https://github.com/anomalyco/rune). It compiles to native binaries and WebAssembly without a garbage collector or Rust-style lifetime parameters, checking side effects at compile time through typed effect declarations (`needs` and `fails`).

Blood skips a central registry like crates.io. First-party packages live directly in the compiler repo under `pkg/`. `pkg/ui` handles GPU rendering, layout, text, controls, accessibility and animation on desktop, while `ui.web` targets the browser.

Two community repos also build on Blood for UI: [BloodUI](https://github.com/Mail-0/BloodUI) tries to replicate GPUI's API in Bloodlang as a source-level drop-in on macOS and Linux, and [RaktUI](https://github.com/rbaljinder/RaktUI) advertises over 200 GPU-accelerated components, themes, native windows and browser canvas output. Both are small, early projects compared with crates.io.

## Where GPUI stands

GPUI is the Apache-2.0 Rust framework behind Zed and Delta. Version [0.3.0](https://crates.io/crates/gpui) shipped to crates.io on December 9, 2026. Its [README](https://github.com/zed-industries/gpui/blob/main/README.md) lists macOS (Metal), Windows (DirectX 11), Linux (wgpu) and WebAssembly, with experimental iOS support, and warns that pre-1.0 versions can break APIs.

| | GPUI 0.3.0 | Blood `pkg/ui` |
|---|---|---|
| Language | Rust | Blood |
| Memory model | Ownership and lifetimes | No GC, compile-time ownership without lifetime parameters |
| Effects / errors | `Result` and traits | Typed effect system (`needs` / `fails`) |
| Packages | Cargo and crates.io | In-repo `pkg/` inside `anomalyco/blood` |
| Desktop | macOS, Windows, Linux | macOS, Linux (documented setup) |
| Web | WebAssembly | `ui.web` |
| Mobile | iOS experimental | In development |
| Components | gpui-kit and Rust crates | Built-in `pkg/ui`, early community kits (BloodUI, RaktUI) |
| License | Apache-2.0 | MIT |
| Maturity | Pre-1.0, powers Zed | Early pre-alpha language and UI stack |

## Running a sample UI

Blood's README runs its UI checklist straight out of a git checkout:

```sh
git clone https://github.com/anomalyco/blood && cd blood
blood run ui.checklist.main
```

System requirements are stricter than Cargo right now. On macOS you need Xcode Command Line Tools 16.3 or newer. On Linux you need Clang 19+, a Vulkan driver, `wgpu-native v29` in `/usr/local`, and dev packages for Wayland, XCB, xkbcommon, FreeType, HarfBuzz and Fontconfig.

GPUI projects install `gpui` (and usually `gpui-kit`) via Cargo and compile with `cargo run`. Windows uses DirectX 11 out of the box without a separate `wgpu-native` install.

## No controlled benchmarks yet

I found no independent benchmark running the same app in GPUI 0.3.0 and Blood `pkg/ui` (or BloodUI). Both draw on the GPU without a webview or garbage collector, so frame times, binary size and memory still need to be measured on your own screen.

## Language risk vs UI risk

Picking GPUI puts a pre-1.0 UI crate inside the mature Rust ecosystem (`serde`, `tokio`, `reqwest`, `rusqlite`, `rust-analyzer`, CI runners). Picking Blood ties both your UI and your entire codebase to a pre-alpha language, compiler and package layout that are still moving fast.

If you want to stay on Rust while following Anomaly's UI work, read [GPUI vs Rune](/blog/gpui-vs-rune/).

## Which one to pick

Use GPUI when you need to ship on macOS, Windows and Linux today, rely on Cargo and crates.io, or want a framework already driving Zed. Look at Blood and BloodUI when you specifically want to try Blood's typed effects and no-lifetime memory model on macOS or Linux without needing stable third-party libraries.

To start with GPUI, check [gpui-starter](/docs/getting-started/) or the [Rust GUI framework comparison](/blog/rust-gui-frameworks-comparison-2026/).
