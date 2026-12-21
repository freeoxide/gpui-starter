---
title: "GPUI vs MyGo: Go's answer to a Rust GPU UI framework"
description: "MyGo brings a GPUI-style native GPU UI to Go, with a webview mode in the same binary. The author's benchmarks show where it wins, where GPUI wins, and why the comparison is closer than the language war suggests."
date: 2026-12-07T23:00:00Z
tags: [Go, GPUI, comparison, MyGo]
draft: false
---

MyGo is the closest thing Go has to GPUI. It is a desktop app framework by egoist that draws native UI on the GPU, ships one Go binary, and can mix in system-webview windows when you need HTML. It requires Go 1.27 or newer. The 1.0 line is in beta, and the engine was rewritten days ago: pre-1.0 MyGo rebuilt the view every frame; 1.0 runs the view once and binds properties to signals so only what changed is laid out and painted.

MyGo's author publishes a detailed benchmark against GPUI on one Mac, which makes the rewrite measurable. Results split by scene, reflecting two different bets about how a UI should update.

## What MyGo is

MyGo is MIT-licensed and written almost entirely in Go. Each window is either:

- a native UI drawn by MyGo's `ui` package on Metal, Direct3D 11, Vulkan, OpenGL, or WebGL 2, or
- a web page in the operating system's own webview (WKWebView, WebKitGTK, WebView2), with a typed Go-to-TypeScript bridge.

Both kinds can live in one app and share menus, dialogs, tray, documents, and updates. Desktop builds need no cgo: native calls go through purego and syscall, so `CGO_ENABLED=0` cross-compilation works. iOS and Android builds are the exception; they use the platform toolchains.

The native UI path is the GPUI analogue. Layout is flexbox plus grid tracks. Styling is function-style attributes. The widget kit is built in: buttons, tables, trees, virtualized lists, a command palette, text editing with IME, overlays, animations, and RTL. Accessibility trees are built on demand and exposed to VoiceOver, Orca, Narrator, and NVDA.

The benchmark below uses 1.0.0-beta.4, released December 7, 2026. Later betas are outside this post. The repository was created on September 26, 2026, so this is a ten-week-old project with a near-daily release cadence.

## Latest features

Benchmarked build: 1.0.0-beta.4, released December 7, 2026.

- 1.0 retained signals: views run once, and property bindings re-run only when a signal they read changes.
- Native GPU windows and system-webview windows ship in one Go binary, sharing menus, dialogs, tray, documents, and updates.
- Native rendering targets Metal, D3D11, Vulkan, OpenGL, and WebGL2.
- Built-in widget kit covers buttons, tables, trees, virtualized lists, a command palette, text editing with IME, overlays, animations, and RTL.
- `ui.Tester` runs windowless tests with a virtual clock and work budgets.
- The `mygo` CLI covers packaging, signing, and signed delta updates.

## How the 1.0 engine works

A MyGo 1.0 view is a Go function that runs once and constructs retained elements:

```go
func counter() {
    n := ui.NewSignal(0)
    ui.Column().Style(page).Children(func() {
        ui.Textf("%d", n).Style(big)
        ui.PrimaryButton("Increment").OnClick(func() {
            n.Update(func(v int) int { return v + 1 })
        })
    })
}
```

Properties bind to a value, a signal, or a closure and re-run only when a signal they read changes. Structural changes use `ui.Show`, `ui.For` (keyed), and `ui.Dynamic`. The hot tree is a pointer-free flat slice with 32-bit indices, so the garbage collector does not scan it. Hierarchical dirty bits let layout and paint skip clean subtrees. Unchanged subtrees are copied at the scene level, and whole-pixel moves are translated without repainting.

GPUI takes a different route. Views rebuild their element trees when state changes and `cx.notify()` runs. There is no virtual DOM diff, but the framework still walks the tree and repaints. GPUI Fast, Longbridge's fork, adds retained rendering and reuse on top of GPUI's API. Plain GPUI and MyGo 1.0 are therefore on opposite sides of the retention question, which is exactly what the benchmark tries to measure.

## The benchmark numbers

The current MyGo benchmark was run on December 7, 2026 on an Apple M5 with 32 GB of RAM, macOS 27.0, a 60 Hz display. It compares MyGo 1.0.0-beta.4 with GPUI 0.2.2, plus NSH, zgui, and Rune. The method is unusually well documented: same small apps, same text generator, same window sizes, five runs of 600 frames per scene, frameworks taking turns, measured from outside the process. CPU per frame excludes GPU work. Peak memory is the highest physical footprint.

The results:

| Metric (median) | MyGo beta.4 | GPUI 0.2.2 |
|---|---|---|
| Counter binary, stripped | 9.8 MB | 3.7 MB |
| Startup, counter | 175.8 ms | 147.7 ms |
| Idle memory, counter | 34.8 MB | 33.9 MB |
| Idle CPU, counter | 0.02% of a core | 0.33% of a core |
| List, 100k rows, CPU/frame | 1.86 ms | 2.34 ms |
| Grid, 600 live cells, CPU/frame | 4.80 ms | 13.72 ms |
| Document, re-wrap, CPU/frame | 2.33 ms | 2.97 ms |
| List peak memory | 112.6 MB | 101.4 MB |
| Grid peak memory | 126.4 MB | 107.1 MB |
| Document peak memory | 121.0 MB | 104.3 MB |

MyGo wins CPU per frame in these scenes and idle CPU by a wide margin. GPUI wins binary size, startup, and peak memory in all three scenes. Both hold 60 fps with p99 frame times around 17 to 19 ms.

The grid scene is the clearest demonstration of the engine difference: 600 cells with one text value changing every frame. MyGo's change-scoped repaint does 4.80 ms of CPU per frame; GPUI 0.2.2 does 13.72 ms. If you are mostly mutating a few leaves in a large retained tree, that is the case for MyGo 1.0.

The list scene is closer: 1.86 ms versus 2.34 ms. Both frameworks virtualize. The document scene is 2.33 ms versus 2.97 ms, again a modest win.

The dashboard port paints a more dramatic picture, but it needs a caveat. At 3,000 table rows and 33,228 elements, MyGo started in 177.7 ms and used 88.8 MB idle, while the GPUI side (gui-bench's gpui-kit app on gpui-pre 0.3.14) started in 631.4 ms and used 251.6 MB. The MyGo side is a pre-beta development commit (5360eea), not a tagged release. MyGo held 55 to 60 fps scrolling where the gpui-kit app dropped to 6.9 to 22.2 fps. But MyGo loses the 1,000,000-row sort probe: 147.4 ms versus 22.6 ms. The dashboard measures a specific app architecture, not GPUI's ceiling. GPUI Fast exists to address the whole-tree rebuild cost.

## What the benchmark does not prove

All of these numbers are author-run on one Mac, with no independent replication. The author states the caveats himself: the machine was in ordinary use, CPU per frame has moved by as much as a third between full runs of the same build, GPU time is excluded, frame times are taken at frame start rather than on screen, and the frameworks do not all use the same list item height. GPUI's core ships without widgets, so its buttons are styled elements and its list has no scrollbar. The GPUI baseline is 0.2.2, not a newer release.

Read small gaps as ties. Read the grid and dashboard gaps as evidence about change-scoped repainting versus whole-tree rebuilds. Do not read them as "Go is faster than Rust" or "MyGo beats GPUI everywhere."

## Go versus Rust

Go teams keep their existing program, toolchain, and libraries, and can cross-compile desktop builds without a C toolchain. MyGo arrives as a library rather than a rewrite of the app.

GPUI takes the opposite position: Rust all the way down, direct access to Rust crates, and an ownership model that makes large UI state explicit. It has been shipping inside Zed and Delta for years. Its binary is less than half the size of MyGo's in the counter benchmark, and it starts faster. Its core has no widget kit, so you assemble components from gpui-kit or your own code, but you get the platform text systems in core and a production reference. The editor-grade text stack is separate Zed crates you adopt explicitly.

MyGo's 1.0 engine is ten weeks old. The API broke from 0.x days ago. The project ships multiple betas per day and skipped a beta.3. Maintenance also rests largely with one person at this age, a procurement risk worth pricing in. Pin versions and expect churn. GPUI is also pre-1.0 and changes often, but its risk is managed breaking releases rather than a brand-new runtime.

## Which one should you pick?

| Dimension | MyGo | GPUI |
|---|---|---|
| Language | Go, plus TypeScript for web windows | Rust |
| License | MIT | Apache-2.0 |
| Platforms | Desktop (macOS/Windows/Linux), iOS/Android beta, Wasm | macOS, Windows, Linux, web, experimental iOS |
| Rendering | Metal, D3D11, Vulkan, OpenGL, WebGL 2, CPU fallback | Metal, DirectX 11, wgpu, Wasm |
| Second UI mode | System webview with typed TS bridge | None in core |
| State model | Retained elements, signals, change-scoped repaint | Rebuild on `cx.notify()`; retention via GPUI Fast |
| Widgets | Large built-in kit | Core is widgetless; gpui-kit/community |
| Binary size | 9.8 MB in the counter bench | 3.7 MB |
| Startup | 175.8 ms | 147.7 ms |
| Idle CPU | 0.02% of a core | 0.33% of a core |
| Testing | `ui.Tester` windowless tests with a virtual clock and work budgets | test-support contexts; no agent CLI |
| Maturity | Ten weeks old, 1.0 beta | Years in Zed/Delta, pre-1.0 |

Pick MyGo if your team is already in Go, if the app is a tool or dashboard with large mostly-static trees and small mutations, if near-zero idle CPU matters, or if you want native and webview windows in one binary. Pick GPUI if you are in Rust, if binary size and startup are binding constraints, or if you want the production history of Zed and the GPUI component ecosystem.

Greenfield teams with no Go code still default to GPUI, where maturity carries weight. Go teams shipping a desktop tool face a different cost calculation: rewriting into Rust outweighs accepting a young framework.

For the primary sources, see the [MyGo documentation](https://mygo.egoist.dev/docs), the [benchmark page](https://mygo.egoist.dev/benchmarks), and the [GPUI repository](https://github.com/zed-industries/gpui). The [gpui-starter docs](/docs/getting-started/) cover the Rust side of this comparison.
