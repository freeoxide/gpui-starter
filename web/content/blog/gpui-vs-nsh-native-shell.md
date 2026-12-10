---
title: "GPUI vs NSH: what \"NSH GPUI\" actually means"
description: "Native Shell has a GPUI backend, but that is not the same as NSH versus GPUI. A practical guide to the three architectures, the benchmark caveats, and when each one fits."
date: 2026-12-09T09:00:00Z
tags: [Rust, GPUI, comparison, Native Shell]
draft: false
---

"NSH GPUI" gets used for three different things, and the difference changes the answer. It can mean Native Shell's GPUI backend, an NSH app embedded inside a GPUI app, or NSH and GPUI compared as standalone frameworks. Only the third one is a fair fight between alternatives. The first two are integration stories.

Lineage explains the blurred labels. Native Shell comes from Longbridge, the company behind GPUI Kit and GPUI Fast. NSH grew out of GPUI work for Longbridge Pro, and its GPUI backend draws an NSH view tree through GPUI Fast. "NSH GPUI" therefore describes one deployment mode more often than a competitor pairing. Each mode buys something different, detailed below.

## What Native Shell is

NSH is an Apache-2.0 framework from Longbridge, first released in October 2026 and at v0.9.0 on December 9, 2026. It targets iOS, Android, macOS, Windows, Linux, the web, and the terminal with one component model. Apps are written in TSX running on QuickJS, in TSX plus Rust through `nshm` crates, or in pure Rust with no JavaScript VM.

Internals center on a Solid-style fine-grained signal graph, a retained shadow tree, Taffy layout, and batched commits. Components run once. Only the bindings that read a changed signal re-run. Each JavaScript or Rust turn becomes one commit, and the platform main thread applies one batch. Text is shaped off the main thread with each platform's own text engine.

Standalone desktop NSH apps use AppKit on macOS, Win32 with Direct2D on Windows, and GTK 4 on Linux. They do not use GPUI. The GPUI backend is for embedding.

## What GPUI is

GPUI is Zed's Rust UI framework. It is GPU-drawn, pre-1.0, and built around entities, views, and a Rust element tree. The application owns the whole surface: text editing, focus, menus, accessibility, and rendering. There is no scripting layer and no mobile target. Zed and Delta are the production proof.

GPUI is pre-1.0 and changes often. The framework is published on crates.io, currently 0.3.0 as of December 9, 2026, and is Apache-2.0 licensed.

## The three architectures

### 1. Standalone NSH

One Rust engine, one app model, a different native backend per platform. Components run once, layout is shared through Taffy, and text input uses the platform's own editor. You get iOS, Android, desktop, web, and terminal from one repository. You do not get pixel-identical rendering across those platforms, because each backend uses native views.

### 2. NSH embedded in GPUI

`nsh-platform-gpui` provides an `AppView`, a GPUI entity view that hosts an NSH tree. The NSH tree is painted by a single GPUI element per surface using GPUI primitives. GPUI owns the window, menus, Dock, notifications, and compositing. NSH owns its content tree, layout, and text shaping. Each commit crosses from the NSH engine thread to the GPUI main thread once, as a single closure.

Docs lead with this mode. A GPUI or GPUI Kit app can load a Rust root or a TSX bundle into a panel, pass host parameters and events, and keep the rest of the app in GPUI. It is a way to add TSX panels or delivered UI to an existing GPUI app, not a way to replace GPUI's renderer.

### 3. GPUI directly

You write Rust, build the element tree, and own everything. There is no scripting VM, no engine thread, and no batch boundary. You get the shortest path from state change to pixels, and you take on text editing, focus, accessibility, and every platform integration yourself or through GPUI Kit.

## Latest features

At v0.9.0, released December 9, 2026:

- One component model spans iOS, Android, desktop, web, and terminal, with a native backend per platform in standalone apps.
- GPUI backend exposes `AppView`, a GPUI entity view hosting an NSH tree as a single GPUI surface per view.
- Apps are written in TSX on QuickJS, in TSX plus Rust through `nshm` crates, or in pure Rust with no JavaScript VM.
- Fine-grained signals pair with Taffy layout and batched commits: components run once, changed bindings re-run, and each turn becomes one commit.
- Signed, sandboxed, capability-gated OTA UI delivery is available where the host allows it.
- `nsh test` runs headless tests against the real runtime.

## Performance: what the numbers actually say

The only direct NSH-versus-GPUI numbers published by NSH come from its own `nsh-perf-bench` on Linux with a 500-row quote table. At 1,000 updates per second, NSH (Rust, GTK 4 backend) used 18% of one core and GPUI Fast used 20%. Call that a tie. At 20,000 updates per second, GPUI Fast used 25% and NSH used 73% to 78%. On a 1,000-boxes-per-frame animation, GPUI Fast used about a third of NSH's CPU.

Those are vendor-run benchmarks on the GTK backend, not the GPUI backend. NSH's own comparison page says its other CPU observations come from different scenarios without a common device, workload, or method. Vendor numbers support a narrower claim: NSH stays competitive for everyday screens and low idle cost, while GPUI Fast leads on sustained dense updates.

The GUI Bench run from December 4, 2026 compared NSH 0.9.0 with gpui-kit 0.11.0 and GPUI Fast 0.1.19 on NSH's standalone GTK backend, not the GPUI backend. Startup numbers are close: 133 ms for NSH, 127 ms for NSH-Rust, 134 ms for GPUI, and 140 ms for GPUI Fast at 300 rows. Idle CPU and hover latency favor NSH. But in the app scenario NSH's default scroll culling builds about 32 rows out of 3,000 while the other frameworks build every element, so the large-list numbers are not measuring the same work. Many GPUI samples were also flagged noisy by the runner. Use the virtual-list scenario for like-for-like comparisons, and do not treat the app scenario as a clean win.

## Platform reach and language

Platform reach gives NSH its clearest advantage. GPUI is desktop and web first: macOS, Windows, Linux, and WebAssembly, plus experimental iOS. NSH ships iOS, Android, desktop, web, and terminal from one codebase, and its GPUI backend covers embedding on the three desktop platforms.

The language tradeoff is real. NSH lets a team write TSX with hot reload and native signals, add Rust for hot paths, or stay in pure Rust. The QuickJS interpreter is slower than a JIT for heavy application code; NSH's own docs recommend keeping handlers light or moving work into Rust. GPUI is Rust all the way down, with no VM boundary and no scripting sandbox, which is simpler for a desktop-first team and harder for a team that wants mobile reach.

## The "one component model" tradeoff

One component model covers behavior, state, layout, and API; visuals diverge by platform. A menu renders as a desktop popup on macOS and a sheet on a phone, and layouts assuming one platform's idioms need platform checks. NSH provides platform props and per-backend difference lists, with base components adapting presentation per device.

Tradeoff accepted: one codebase and one test suite, without pixel identity and with per-backend gaps. GPUI reverses the bargain: one renderer and one drawing model on every desktop, at the cost of building every control and platform integration in-house.

## What the code looks like

A minimal NSH counter in TSX, from the docs:

```tsx
import { mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";

function App() {
  const count = signal(0);
  return (
    <View class="flex-1 items-center justify-center gap-4 bg-background">
      <Text class="text-3xl font-semibold">{count()}</Text>
      <View onPress={() => count.update((c) => c + 1)} role="button"
            class="rounded-(--radius) bg-primary px-5 py-3">
        <Text class="text-lg text-primary-foreground">Tap</Text>
      </View>
    </View>
  );
}

mount(() => <Window id="main">{App}</Window>);
```

The same counter in GPUI:

```rust
struct Counter {
    count: usize,
}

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

Embedding an NSH root in a GPUI app, condensed from the GPUI backend docs:

```rust
use gpui::{AppContext, WindowOptions};
use nsh_platform_gpui::{set_ui_sets, App, AppOptions, AppView, Root};

set_ui_sets(vec![nsh_base::registry(), my_app::registry()]);
gpui_platform::application().run(|cx| {
    cx.open_window(WindowOptions::default(), |window, cx| {
        cx.new(|cx| {
            let view = AppView::new(AppOptions::default(), window, cx);
            view.load(App::Rust(Root::of::<my_app::App>()));
            view
        })
    })
    .detach();
});
```

The embedding path is the one to pilot first if you already have a GPUI app. Test document state, keyboard behavior, text input, and accessibility before committing a whole screen to it.

## Which one should you pick?

| Dimension | NSH (standalone) | NSH on GPUI | GPUI directly (incl. GPUI Fast where noted) |
|---|---|---|---|
| Platforms | iOS, Android, desktop, web, terminal | Desktop GPUI hosts | macOS, Windows, Linux, web, experimental iOS |
| Rendering | Native views per backend | One GPUI surface per NSH view | GPU-drawn by GPUI |
| App language | TSX, TSX + Rust, or Rust | Rust host + TSX or Rust view | Rust |
| State model | Fine-grained signals, batched commits | Same, with one thread hop | Entities and views |
| Text and accessibility | Platform editors and trees | GPUI text + AccessKit | Self-drawn, AccessKit |
| Performance shape | Low idle cost, loses to GPUI Fast at sustained 20k updates/s | No public backend-specific benchmark | Strongest at sustained dense updates in GPUI Fast's vendor bench; no cross-framework GPU-backend result |
| Maturity | v0.9.0, weekly releases | Newest part, documented parity gaps | Pre-1.0, Zed-scale proof |

Pick NSH when the product needs phones, desktop, web, or terminal from one codebase, when platform-native text input and accessibility matter more than pixel identity, or when you want signed, sandboxed, capability-gated UI delivery where the host allows it. Pick GPUI when you are building a desktop-first Rust app with sustained dense rendering, custom drawing, or editor-like text, and you want a crates.io dependency with Zed as the reference.

Pick NSH-on-GPUI when you already have a GPUI app and want to add TSX panels or a migration path one screen at a time. Do not treat it as a drop-in replacement for GPUI's renderer, and do not expect the GPUI backend to match NSH's native backends feature for feature. Among other documented differences, the docs list gaps around blur, backdrop filters, mix-blend modes, transformed text, and custom accessibility actions.

Absorbable tradeoffs matter more than abstract speed rankings. Both projects are pre-1.0: NSH shipped nine minor releases in under two months and removed old API names in 0.9, while GPUI carries breaking changes of its own.

For the deeper background, start with the [NSH docs](https://nsh.dev/docs), the [GPUI backend page](https://nsh.dev/docs/gpui), and the [GPUI repository](https://github.com/zed-industries/gpui). If you want the GPUI side of this stack, the [gpui-starter docs](/docs/getting-started/) cover the architecture this site is built on.
