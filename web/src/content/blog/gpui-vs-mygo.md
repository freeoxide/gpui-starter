---
title: "GPUI vs MyGo: Rust and Go GPU UI frameworks"
description: "Compare GPUI and MyGo on rendering, platforms, widgets and maturity, with the author’s published figures for startup, memory, binary size and CPU."
date: 2026-12-07T23:00:00Z
updated: 2026-12-22
tags: [Go, GPUI, comparison, MyGo]
draft: false
---

MyGo suits Go teams that want native GPU windows and system webviews in one binary. GPUI suits Rust teams and has the longer production record. In the MyGo author's own benchmark, MyGo used less CPU per frame, while GPUI had a smaller binary, faster startup and lower peak memory.

Project details are current as of December 22, 2026.

## What MyGo is

[MyGo](https://github.com/egoist/mygo) is an MIT-licensed framework for desktop apps in Go. Each window shows one of two interfaces, and an app can mix them:

- **Native UI**, written in Go with the `ui` package and drawn by MyGo.
- **A web page**, shown in WKWebView, WebKitGTK or WebView2, with a generated TypeScript client for calling Go.

The repository was created on September 26, 2026. The latest release is [1.0.0-beta.14](https://github.com/egoist/mygo/releases) from December 17. Desktop builds need Go 1.27 or later and no cgo. The same app can also target [iOS and Android](https://mygo.run/docs/mobile), which need the platform toolchains.

[MyGo's renderer](https://github.com/egoist/mygo/blob/main/docs/ui/rendering.md) uses Metal on macOS and iOS, Direct3D 11 on Windows, Vulkan on Linux, OpenGL on Android and WebGL 2 in browsers. It has a CPU fallback.

## What GPUI is

GPUI is the Apache-2.0 Rust UI framework behind the Zed editor and Delta. Version [0.3.0](https://crates.io/crates/gpui) reached crates.io on December 9, 2026. The [README](https://github.com/zed-industries/gpui/blob/main/README.md) lists macOS, Windows, Linux and WebAssembly, with experimental iOS support, and warns that pre-1.0 releases can include breaking API changes. It draws through Metal on macOS, DirectX 11 on Windows, and wgpu on Linux and the web.

GPUI's core supplies elements, layout, text and input. Buttons, tables and dialogs come from libraries such as [gpui-kit](https://github.com/longbridge/gpui-kit).

## How each framework updates the UI

A MyGo 1.0 view runs once. Properties bind to signals, and each frame [copies clean subtrees from the previous scene](https://github.com/egoist/mygo/blob/main/docs/ui/rendering.md#partial-updates-and-idle-windows) and redraws only damaged regions. This counter is from the MyGo README:

```go
func view() {
	n := ui.NewSignal(0)
	ui.Column().Style(page).Children(func() {
		ui.Textf("%d", n).Style(s.FontSize(40), s.FontWeight(s.Bold))
		ui.PrimaryButton("Increment").OnClick(func() { n.Update(func(v int) int { return v + 1 }) })
	})
}
```

A GPUI view builds an element tree from Rust state each time it renders. Calling `cx.notify()` requests another render. Views embedded with `.cached(style)` can reuse their previous frame until they are notified.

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
                    .label("Increment")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
    }
}
```

[GPUI Fast](https://github.com/longbridge/gpui-fast), a Longbridge fork, adds more reuse between frames. gpui-kit 1.0 exposes it through the `gpui-fast` feature.

## Benchmark results

The [MyGo benchmark page](https://mygo.run/benchmarks) compares small equivalent apps in five frameworks. It was measured on December 7, 2026 on an Apple M5 with 32 GB of memory, macOS 27.0 and a 60 Hz limit, using MyGo 1.0.0-beta.4 and GPUI 0.2.2. Neither is the current version.

| Median result | MyGo | GPUI |
|---|---|---|
| Stripped counter binary | 9.8 MB | 3.7 MB |
| Counter startup | 176 ms | 148 ms |
| Counter memory at rest | 34.8 MB | 33.9 MB |
| Counter CPU at rest, share of a core | 0.02% | 0.33% |
| 100,000-row list, CPU per frame | 1.86 ms | 2.34 ms |
| 600 changing cells, CPU per frame | 4.80 ms | 13.7 ms |
| Document re-wrap, CPU per frame | 2.33 ms | 2.97 ms |
| List peak memory | 113 MB | 101 MB |
| Changing cells peak memory | 126 MB | 107 MB |
| Document peak memory | 121 MB | 104 MB |

Both reached 60 fps in all three animated scenes.

A second, [larger dashboard test](https://github.com/egoist/mygo/blob/main/benchmarks/README.md) builds 3,000 table rows without virtualization. A pre-beta MyGo commit started in 178 ms and used 89 MB at rest. The gpui-kit 0.11.0 app started in 631 ms and used 252 MB. GPUI was faster at sorting a separate 1,000,000-row virtual list, at 23 ms against 147 ms.

### Limits of these results

- MyGo's author ran the tests on one Mac that was in ordinary use.
- CPU per frame moved by up to a third between full runs, so the page advises reading small gaps as ties.
- CPU time excludes GPU work.
- The dashboard avoids virtualization on purpose. GPUI apps normally use `uniform_list` or a virtualized table for thousands of rows.

## GPUI and MyGo compared

| | MyGo 1.0 beta | GPUI 0.3.0 |
|---|---|---|
| Language | Go; TypeScript for web pages | Rust |
| License | MIT | Apache-2.0 |
| Desktop | macOS, Windows, Linux | macOS, Windows, Linux |
| Other targets | iOS, Android, browsers | Web; experimental iOS |
| Webview windows | Built in | Not in core |
| Widgets | Built in | From gpui-kit or your own code |
| Accessibility | [VoiceOver, Orca, Narrator, NVDA](https://github.com/egoist/mygo/blob/main/docs/ui/accessibility.md) | [AccessKit](https://github.com/zed-industries/gpui/blob/main/docs/src/app/accessibility.md), with roles set per element |
| UI tests | `ui.NewTester` | `test-support` feature |
| Packaging and updates | Built into the `mygo` CLI | Separate tools |
| Maturity | Repository about three months old | Used by Zed and Delta |

## Which one to choose

Choose MyGo if your code is already in Go, you want webview and native windows together, or large screens change only a few values at a time. Pin the version, because the project is still in beta and releases often.

Choose GPUI if your code is in Rust or you want a framework already proven in a large editor. [gpui-starter](/docs/getting-started/) gives a GPUI project navigation, themes, forms and SQLite. The [performance guide](/docs/performance/) covers list virtualization and render loops.
