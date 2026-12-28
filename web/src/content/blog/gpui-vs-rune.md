---
title: "GPUI vs Rune: Rust GPU UI frameworks compared"
description: "Compare GPUI and Rune on platforms, state, animation, headless testing, installation and published benchmarks, with guidance on which Rust UI framework to use."
date: 2026-12-08T10:00:00Z
updated: 2026-12-22
tags: [Rust, GPUI, comparison, Rune]
draft: false
---

Choose GPUI for a versioned crate with years of use in the Zed editor. Choose Rune if spring animation, Android or headless verification matters more than a stable release. Published benchmarks do not show one framework winning every workload.

Details are current as of December 22, 2026.

## What Rune is

[Rune](https://github.com/anomalyco/rune) is an MIT-licensed Rust UI framework from Anomaly. The repository was created on October 22, 2026, and has no tagged releases. It is a separate codebase; its authors [recommended against forking GPUI](https://github.com/anomalyco/rune/blob/dev/research/01-gpui-zed-warp.md).

Rune draws with its own Metal backend on macOS and with wgpu elsewhere by default. It has its own [layout engine](https://github.com/anomalyco/rune/blob/dev/ARCHITECTURE.md) for flexbox, grid and block layout, and shapes text with Parley.

## What GPUI is

GPUI is the Apache-2.0 Rust UI framework behind the Zed editor and Delta. Version [0.3.0](https://crates.io/crates/gpui) reached crates.io on December 9, 2026. The [README](https://github.com/zed-industries/gpui/blob/main/README.md) lists macOS, Windows, Linux and WebAssembly, with experimental iOS support, and warns that pre-1.0 releases can include breaking API changes. It draws through Metal on macOS, DirectX 11 on Windows, and wgpu on Linux and the web.

Text goes through each platform's own text system on macOS and Windows. Components come from libraries such as [gpui-kit](https://github.com/longbridge/gpui-kit).

## GPUI and Rune compared

| | Rune | GPUI 0.3.0 |
|---|---|---|
| Install | Git dependency pinned to a commit | `cargo add gpui gpui_platform` |
| License | MIT | Apache-2.0 |
| Desktop | macOS, Windows, Linux | macOS, Windows, Linux |
| Android | [Built](https://github.com/anomalyco/rune/blob/dev/PLAN.md#10-milestones) | Not listed |
| iOS | In progress | Experimental |
| Web | [Experimental](https://github.com/anomalyco/rune/blob/dev/WEB.md); WebGPU with a CPU fallback | WebAssembly; WebGPU or WebGL2 |
| State | Plain struct, view function, queued handlers | Entities, views and `cx.notify()` |
| Components | `rune-kit`, in the same repository | gpui-kit or your own |
| Hot reload | `rune dev` | `hot-reload` feature with `dx serve --hot-patch` |
| Production use | Too new for a long record | Zed and Delta |

## Installing each framework

Rune's README asks you to pin a commit from its `dev` branch:

```toml
[dependencies]
rune = { git = "https://github.com/anomalyco/rune", rev = "<dev rev>" }
```

The [README](https://github.com/anomalyco/rune#add-it) says no `[patch.crates-io]` entries are required.

GPUI comes from crates.io:

```toml
[dependencies]
gpui = "0.3.0"
gpui_platform = "0.3.0"
```

## State and views

A Rune view is a function from your state to a keyed element tree. This is shortened from the README, with theme colors removed:

```rust
fn view(s: &State, _: &mut Cx<State>) -> El {
    let knob = el()
        .key("knob")
        .size(18.0, 18.0)
        .radius(9.0)
        .absolute(if s.on { 18.0 } else { 2.0 }, 2.0);

    el()
        .key("switch")
        .role("switch")
        .label("Lights")
        .checked(s.on)
        .focusable(true)
        .size(38.0, 22.0)
        .motion(motion::SNAPPY)
        .on_press(|s: &mut State| s.on = !s.on)
        .child(knob)
}
```

Handlers receive `&mut State` between frames, and Rune then runs the view again.

A GPUI view is a Rust type that implements `Render`. You update it through its context and call `cx.notify()`:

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

## Animation

Animation is the clearest design difference. Rune [stores springs as retained tracks](https://github.com/anomalyco/rune/blob/dev/PLAN.md) and advances them without running view code. A redirected spring keeps its position and velocity, layout changes animate per edge, and removed elements stay mounted until they fade out.

GPUI 0.3.0 has timed animations, easing functions and springs that can be redirected without a restart. It has no built-in equivalent of Rune's automatic per-edge layout animation.

Rune still runs layout, default animation and painting on one UI thread. A general render thread is a [plan, not a current feature](https://github.com/anomalyco/rune/blob/dev/ARCHITECTURE.md).

## Headless testing for coding agents

Every Rune app can run without a window on a virtual clock. Command-line flags cover common checks:

- `--snap` renders a PNG.
- `--tree` prints the element tree.
- `--script` replays input.
- `--trace` records motion.

GPUI has a Rust test harness behind the `test-support` feature, including simulated input. gpui-kit 1.0 adds a debug-only `driver` feature for scripted input and screenshots. You add these to a project yourself.

## Rune vs GPUI benchmarks

Two authors of competing frameworks have measured both. Neither test comes from Rune or Zed.

[MyGo's benchmark](https://mygo.run/benchmarks) ran on an Apple M5 on December 7, 2026, with Rune 0.0.1 and GPUI 0.2.2:

| Median result | Rune | GPUI |
|---|---|---|
| Stripped counter binary | 23.3 MB | 3.7 MB |
| Startup | 145 ms | 148 ms |
| 100,000-row list, CPU per frame | 1.94 ms | 2.34 ms |
| 600 changing cells, CPU per frame | 5.17 ms | 13.7 ms |
| 600 changing cells, 99th percentile frame time | 33.3 ms | 18.3 ms |
| Document re-wrap, CPU per frame | 3.82 ms | 2.97 ms |

[One's benchmark](https://onestack.dev/docs/benchmarks) ran on an Apple M2 on December 20, 2026:

| Result | Rune | GPUI |
|---|---|---|
| Row hover, 30 rows | 36.6 ms | 70.1 ms |
| Chart toggle, 3,000 rows | 48.0 ms | 158.8 ms |
| Memory, 30 rows | 97.2 MB | 112.3 MB |
| Scrolling 1,000,000 rows | 0.7 fps | At least 58.5 fps |

Rune responded faster in the dashboard and used less CPU for changing cells. GPUI had steadier frames in the first test and scrolled the very large list, where Rune stalled. Both frameworks have changed since, so test your own workload.

Rune's [own study](https://github.com/anomalyco/rune/blob/dev/research/33-real-bottlenecks.md) measures its frame costs. Median scrolling frames took 0.56 to 1.93 ms in its agent transcript, task board and chat views, while resizing the chat app took 18.4 ms.

## Which one to choose

Choose Rune if:

- animation is central to the product
- you need Android from the same Rust code
- agents must render and inspect the UI without a display
- you can pin commits and review each update

Choose GPUI if:

- you want normal Cargo version updates
- your app is a desktop tool with large lists or heavy text
- you want a framework with a large app already built on it

Rune [does not accept pull requests](https://github.com/anomalyco/rune#contributing), so fixes go through its issue tracker. GPUI is also pre-1.0 and can break APIs between releases.

To try GPUI, start with [gpui-starter](/docs/getting-started/). For Anomaly's language-level GPU UI stack, read [GPUI vs Blood and BloodUI](/blog/gpui-vs-blood-bloodui/). For other options, see the [Rust GUI framework comparison](/blog/rust-gui-frameworks-comparison-2026/).
