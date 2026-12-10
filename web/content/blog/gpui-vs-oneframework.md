---
title: "GPUI vs OneFramework: sorting out the name, then the GPU story"
description: "OneFramework is four different things. The only real UI framework among them is One at onestack.dev. This compares its hybrid native and GPU model with GPUI's custom renderer."
date: 2026-12-10T23:00:00Z
tags: [Rust, GPUI, comparison, One, React]
draft: false
---

"OneFramework" is not one thing. Search for it and you get a WordPress tech blog, an Ethical AI and agents project, a dormant 2019 Java test-automation repository, and One at [onestack.dev](https://onestack.dev). Only the last one is a current UI framework with a rendering story you can compare to GPUI. The other three do not render UI at all.

This compares GPUI and One. The title keeps "OneFramework" because that is the name people search for; the body uses One, the framework's actual name. Oneframework.net is a web-development blog, not an installable framework.

## What One is

One is an MIT-licensed cross-platform app framework by Nate Wienert, now at v3.2.5 as of December 10, 2026. It targets web, iOS, macOS, Android, and Linux from a React and TypeScript codebase. You write TSX and a portable subset of HTML and CSS. A single `one` binary handles create, dev, build, check, test, verify, and even an MCP server for coding agents.

The current v3 is a significant pivot. One v1 and v2 were a Vite plugin for React Native. v3 drops Vite, Metro, and Babel for a standalone Bun-based toolchain. If you read an article describing One as a Vite plugin, it is describing v2, not the current release.

The architecture is hybrid. On the web, React renders to the browser DOM. On native platforms, a shared C++20 scene core lays out a portable HTML/CSS subset, and the app mixes real platform controls (UIKit, SwiftUI, AppKit, Material 3, GTK) with Skia Canvas and WGSL shaders in the same tree. React and JavaScript run on the UI main thread in embedded Bun or JavaScriptCore, with heavy work pushed to C++ job pools and background workers. Release builds ahead-of-time compile the JavaScript.

GPUI takes the opposite route and draws every pixel itself. One keeps platform-native controls, then adds GPU layers where custom drawing helps.

## Latest features

At v3.2.5, released December 10, 2026:

- v3 ships a Bun-based `one` binary and drops the Vite, Metro, and Babel toolchain used by v1 and v2.
- A C++20 scene core mixes real UIKit, AppKit, Material, and GTK controls with custom drawing in the same tree.
- Skia Canvas and WGSL shaders provide opt-in GPU surfaces through `UI.Canvas` and `UI.Shader`.
- `one/values` compiles fine-grained signals and motion expressions to a bytecode VM evaluated per display tick.
- `one check` enforces the portable subset while writing, `one verify` audits accessibility and layout, and `one mcp` runs an MCP server for coding agents.
- Targets cover web, iOS, macOS, Android, and Linux.

## GPU rendering

GPU coverage separates the frameworks on native platforms, and precision matters here.

GPUI puts all rendering in its GPU pipeline. The renderer batches a small primitive set (rounded rectangles, shadows, paths, glyphs, images) and draws through Metal on macOS, DirectX 11 on Windows, and wgpu on Linux and the web. Zed's stated 120 fps / 8 ms goal is the design target. There is no native control layer to fall back on. If GPUI does not draw it, it does not appear.

One layers GPU work over native controls. The C++ core handles layout, hit testing, gestures, and compositing. GPU acceleration is used for filters, clips, shadows, and animations in the core. On top of that, you can opt into:

- `UI.Canvas` for Skia 2D drawing. It replays GPU pictures off the main thread on iOS and macOS, rasterizes on the CPU on Android's main thread, and is unavailable on Linux.
- `UI.Shader` for WGSL shaders, using Metal on iOS and macOS, Vulkan on Android and Linux, and WebGPU with a fallback on the web.
- `UI.ShaderEffect` for backdrop sampling, which is iOS and macOS only, with a fallback elsewhere.
- `one/game` for 3D through WebGPU or the host GPU.

So One's GPU is a set of opt-in surfaces, not a single renderer. For everyday UI, you get native controls and GPU compositing. For custom visuals, you get Canvas and shaders. The coverage is uneven by platform: Linux has no Canvas, Android Canvas is CPU-bound, and backdrop shader effects degrade outside Apple platforms.

Which model is better depends on what you are building. If the UI is made of standard controls and one or two custom visual moments, One gives you native behavior and a GPU escape hatch. If the UI is the visual product, GPUI gives you one renderer with the same primitive set everywhere.

## Performance evidence

One publishes detailed, dated benchmarks. The December 2026 tables include device, build hash, fixture, and forward and reverse medians. On an iPad Pro heavy-list launch, One measured 390 ms and 44 MB, versus UIKit at 563 ms and 51 MB, Exact at 517 ms and 44 MB, and React Native at 1,682 ms and 149 MB. A 10,000-row list fling held 120.0 callbacks per second with a p95 of 8.45 ms. Chat scroll had a p95 of 26 to 33 ms, versus 59 to 65 ms for React Native and 122 to 138 ms for Exact.

Those numbers are strong. They are also vendor-run, on self-selected fixtures, without independent replication. One's own tables show it losing in places: Native Shell beat One on ShopBench cold launch (102 ms versus 219 ms), and AppKit beat One on macOS Markdown scroll (59.9 versus 52.2 fps). The iOS release download in One's Everbloom fixture was about 32 MB, versus 6.2 MB for React Native. First-frame memory was competitive at about 44 MB, but download size is a real cost.

There is no One-versus-GPUI benchmark. Do not infer one from the tables. GPUI's performance evidence is different in kind: years of Zed and Delta frames, a 120 fps design goal, and no public cross-framework benchmark suite. Comparison therefore rests on architecture rather than cross-framework numbers.

## Architecture and developer experience

| Dimension | One v3.2.5 | GPUI 0.3.0 |
|---|---|---|
| Language | TypeScript and React, portable HTML/CSS | Rust |
| Web rendering | Browser DOM, SSR/SSG/SPA | GPUI renderer on WebAssembly |
| Native rendering | C++20 scene core plus real platform controls, Skia Canvas, WGSL shaders | GPUI's own GPU renderer on every platform |
| Platforms | Web, iOS, macOS, Android, Linux | macOS, Windows, Linux, web, experimental iOS |
| State | React hooks, custom reconciler, `one/values` signals | Rust state, entities, `cx.notify()` |
| Layout / text | Portable CSS subset compiled to `.pcss`; CoreText/HarfBuzz; vendor reports ~200/224 on its own app-CSS suite, with internal docs disagreeing (203/224 vs 200/224) | Taffy flex/grid; platform text systems |
| Accessibility | Semantic HTML and real native controls inherit platform a11y; drawn Canvas/shader content has no a11y claim; `one verify` audits on supported hosts | AccessKit; custom-drawn content depends on labelling elements |
| Widgets | `one/ui` catalog and native controls | Core primitives; gpui-kit or your own |
| Tooling | Single `one` binary, hot reload, `one verify`, MCP server | Cargo, `cargo run`, test-support, inspector; subsecond hot reload behind a feature |
| Maturity | v3 is days old; rapid patches | Pre-1.0, but years of production use |
| License | MIT | Apache-2.0 |

One's developer experience is aimed at React and React Native teams. You keep TypeScript, JSX, Tailwind-style styling, and the npm ecosystem. The CLI installs without Node, Bun, or npm on the user's machine, because it embeds Bun. Hot reload is fast. `one check` enforces the portable subset while you write, and `one verify` audits accessibility, layout overflow, 200% text size, and scroll frame time.

GPUI's developer experience is aimed at Rust teams. You get a Tailwind-like Rust API, platform text systems with the editor-grade stack in separate Zed crates, and direct control of the paint. You also get the entity model, the borrow checker, and a smaller component ecosystem. There is no React reconciler, no JavaScript runtime, and no bundle.

## What the code looks like

A minimal One app:

```tsx
export default function App() {
  return (
    <main style={{ padding: 32 }}>
      <h1>Hello from One</h1>
    </main>
  )
}
```

A WGSL shader in the same React tree, for the GPU angle:

```tsx
import * as UI from 'one/ui'

export function Gradient() {
  return (
    <UI.Shader
      style={{ width: 240, height: 120 }}
      fallback={<div style={{ width: 240, height: 120, backgroundColor: '#274563' }} />}
      source={String.raw`
        fn shade(uv: vec2f) -> vec4f {
          return vec4f(uv.x * 0.4, uv.y * 0.5, 0.65, 1.0);
        }
      `}
    />
  )
}
```

A GPUI counter, for contrast:

```rust
impl Render for Counter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_4()
            .child(div().text_3xl().child(self.count.to_string()))
            .child(
                div()
                    .id("increment")
                    .px_5()
                    .py_3()
                    .bg(cx.theme().primary)
                    .text_color(cx.theme().primary_foreground)
                    .rounded(cx.theme().radius)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.count += 1;
                        cx.notify();
                    }))
                    .child("Tap"),
            )
    }
}
```

## Which one should you pick?

Pick One if you have a React or React Native team, you need web plus phone plus desktop from one codebase, and you want real native controls with a GPU escape hatch. Accept a brand-new v3, a roughly 32 MB iOS download in the vendor fixture, an ecosystem that is still forming, and the fact that Windows is not a first-class platform in the current matrix.

Pick GPUI if you have a Rust team, you are building a desktop or web tool where frame latency and text throughput dominate, and you want one renderer with full pixel control. Accept the entity model, the absence of native controls, the pre-1.0 churn, and the smaller component ecosystem.

Do not pick either based on a "fastest" headline. One's benchmarks are detailed but self-run; GPUI's 120 fps claim is a design goal backed by a shipped editor, not a cross-framework result. Product shape decides the pick. Mostly standard controls across many platforms favors One. Mostly custom drawing on the desktop favors GPUI, with one renderer carrying every pixel.

For primary sources, read the [One documentation](https://onestack.dev/docs/introduction), the [runtime architecture](https://onestack.dev/docs/runtime), the [graphics docs](https://onestack.dev/docs/graphics), and the [GPUI repository](https://github.com/zed-industries/gpui). If you want to see the GPUI side in a real app, the [gpui-starter architecture docs](/docs/architecture/) walk through it.
