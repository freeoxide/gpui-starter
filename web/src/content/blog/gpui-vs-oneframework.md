---
title: "GPUI 0.3 vs OneFramework (One 3.19): benchmarks & limits"
description: "Compare GPUI 0.3.0 and One 3.19 (onestack.dev): platforms, native controls vs GPU drawing, code, and vendor gui-bench results (46.7 MB vs 112.3 MB)."
date: 2026-12-10T23:00:00Z
updated: 2026-12-28
tags: [Rust, GPUI, comparison, One, React]
draft: false
---

Choose One if your team writes React and needs the web, iOS and Android from one codebase. Choose GPUI if your team writes Rust and the product is a desktop app. One mixes platform controls with custom drawing; GPUI draws the whole interface.

"OneFramework" here means [One](https://onestack.dev), the framework in the [onejs/one repository](https://github.com/onejs/one). Other projects share the name, including an unrelated [test automation framework](https://github.com/srinu-kodi/OneFramework). Details are current as of December 22, 2026.

## What One is

One is an MIT-licensed framework that runs React on its own engine. [Version 3.19.0](https://github.com/onejs/one/releases) was released on December 21, 2026, and the [status page](https://onestack.dev/docs/status) calls the project alpha.

On the web, One renders to the DOM. On native platforms, a [shared C++ core](https://onestack.dev/docs/runtime) handles layout and input, and places real UIKit, SwiftUI, AppKit, Material 3 and GTK controls beside HTML and CSS content. Release builds compile JavaScript ahead of time to machine code.

Version 3 bundles with Bun and drops Vite, Metro and Babel. Articles that describe One as a Vite-based framework refer to earlier versions. The project has an [upgrade guide from v2](https://onestack.dev/docs/upgrade).

## What GPUI is

GPUI is the Apache-2.0 Rust UI framework behind the Zed editor and Delta. Version [0.3.0](https://crates.io/crates/gpui) reached crates.io on December 9, 2026. The [README](https://github.com/zed-industries/gpui/blob/main/README.md) lists macOS, Windows, Linux and WebAssembly, with experimental iOS support, and warns that pre-1.0 releases can include breaking API changes. It draws through Metal on macOS, DirectX 11 on Windows, and wgpu on Linux and the web.

Its core has no native controls and no JavaScript runtime. Ready-made components come from libraries such as [gpui-kit](https://github.com/longbridge/gpui-kit).

## Platforms and architecture

| | One 3.19 | GPUI 0.3.0 |
|---|---|---|
| Language | TypeScript and React | Rust |
| Web | DOM, with server rendering or static output | WebAssembly and a canvas |
| iOS | Furthest along of One's targets | Experimental |
| Android | Supported, behind iOS, web and macOS | Not listed |
| macOS | Supported | Supported |
| Linux | Supported, behind Android | Supported |
| Windows | Runs; installed release builds in progress | Supported |
| Controls | Platform controls and `one/ui` | gpui-kit or your own |
| State | React and `one/values` | Rust structs, entities and `cx.notify()` |
| License | MIT | Apache-2.0 |

The One column follows its [status page](https://onestack.dev/docs/status).

## GPU drawing

GPUI sends every element through its renderer. One adds GPU surfaces where you ask for them, and [support varies by platform](https://onestack.dev/docs/graphics):

- `UI.Shader` runs a WGSL fragment shader inside an element.
- `UI.Canvas` draws with Skia on iOS, macOS and Android. Android rasterizes on the CPU, and Linux has no Canvas.
- `UI.ShaderEffect` samples the content behind it on iOS and macOS. Android and Linux show a fallback.

If most of the interface is standard controls, One supplies them. If most of it is custom drawing, GPUI gives you one drawing API across its platforms.

## Code comparison

A minimal One page:

```tsx
export default function App() {
  return (
    <main style={{ padding: 32 }}>
      <h1>Hello from One</h1>
    </main>
  )
}
```

A GPUI counter with a gpui-kit button:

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
                    .label("Tap")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
    }
}
```

## One vs GPUI benchmark

One publishes a [desktop comparison that includes GPUI](https://onestack.dev/docs/benchmarks), dated December 20, 2026. It runs the [gui-bench](https://github.com/zortax/gui-bench) dashboard on an Apple M2 MacBook Air at 60 Hz. These are vendor-run numbers, and the page does not say which GPUI version was tested.

| Result, lower is better | One | GPUI |
|---|---|---|
| Row hover, 30 rows | 15.2 ms | 70.1 ms |
| Chart toggle, 30 rows | 25.0 ms | 76.0 ms |
| Menu open, 30 rows | 26.8 ms | 66.8 ms |
| Chart toggle, 3,000 rows | 32.5 ms | 158.8 ms |
| Memory, 30 rows | 46.7 MB | 112.3 MB |
| Scrolling 1,000,000 rows, CPU | 9.7% | 10.8% |

One led every row. These are vendor measurements, and the page does not state which GPUI version it used. The dashboard does not virtualize its rows, so the 3,000-row case measures large element trees. In the virtualized scrolling test, the two were close.

The same page lists a cost for One: an estimated iOS download of 31.8 MB for its storefront app, against 6.2 MB for React Native.

## Tooling

One's CLI covers creation, development, builds and tests. `one check` reports code that will not work across targets, `one verify` audits production builds, and `one mcp` serves the documentation and those checks to coding agents.

GPUI projects use Cargo. GPUI adds a `test-support` feature for tests, an element inspector, and a `hot-reload` feature that works with `dx serve --hot-patch`.

## Which one to choose

Choose One for a React team, a product that needs mobile and web, or an interface built mostly from platform controls. Expect alpha-stage changes, and test Windows and Linux early.

Choose GPUI for a Rust team building a desktop tool with custom drawing or heavy text. Expect to write more components yourself and to handle breaking changes before 1.0.

For the GPUI route, start with [gpui-starter](/docs/getting-started/) or read its [architecture](/docs/architecture/). For related comparisons, see [GPUI vs Native Shell (NSH)](/blog/gpui-vs-nsh-native-shell/), [GPUI vs Expo Exact](/blog/gpui-vs-expo-exact/) and the [Rust GUI framework comparison](/blog/rust-gui-frameworks-comparison-2026/).
