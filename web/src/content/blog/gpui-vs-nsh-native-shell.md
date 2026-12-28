---
title: "GPUI vs Native Shell (NSH): which should you use?"
description: "Native Shell can run standalone or embed inside a GPUI app. Compare NSH, its GPUI backend and plain GPUI on platforms, language, rendering and benchmarks."
date: 2026-12-09T09:00:00Z
updated: 2026-12-22
tags: [Rust, GPUI, comparison, Native Shell]
draft: false
---

Use Native Shell (NSH) when one app must reach phones, desktops and the web with native views. Use GPUI for a desktop-first Rust app with dense, custom-drawn screens. If you already have a GPUI app, NSH's GPUI backend can embed a TSX or Rust panel inside it.

Details are current as of December 22, 2026, when the latest NSH release was v0.10.1.

## Three meanings of "NSH GPUI"

| Setup | Who owns the window | Who draws |
|---|---|---|
| Standalone NSH | NSH | Each platform's native views |
| NSH embedded in GPUI | Your GPUI app | GPUI Fast |
| GPUI alone | Your GPUI app | GPUI |

A standalone NSH desktop app does not use GPUI.

## What Native Shell is

[Native Shell](https://github.com/longbridge/nsh) is an Apache-2.0 framework from Longbridge, the company behind [GPUI Kit](https://github.com/longbridge/gpui-kit) and [GPUI Fast](https://github.com/longbridge/gpui-fast). Its first release, v0.1.0, was on October 17, 2026. [v0.10.1](https://github.com/longbridge/nsh/releases) followed on December 18.

You can write an app in TSX on QuickJS, in TSX with Rust modules, or entirely in Rust with no JavaScript engine. Components run once, and changed signals update only the bindings that read them. The [platform table](https://github.com/longbridge/nsh#platforms) lists these backends:

- iOS: UIKit
- Android: Android views
- macOS: AppKit
- Windows: Win32 and Direct2D
- Linux: GTK 4
- Web: HTML and CSS
- Terminal: ratatui
- Inside GPUI apps: GPUI Fast

Shared components keep one API while presentation adapts. For example, a menu is a popup on desktop and a sheet on a phone.

## What GPUI is

GPUI is the Apache-2.0 Rust UI framework behind the Zed editor and Delta. Version [0.3.0](https://crates.io/crates/gpui) reached crates.io on December 9, 2026. The [README](https://github.com/zed-industries/gpui/blob/main/README.md) lists macOS, Windows, Linux and WebAssembly, with experimental iOS support, and warns that pre-1.0 releases can include breaking API changes. It draws through Metal on macOS, DirectX 11 on Windows, and wgpu on Linux and the web.

You write views in Rust and GPUI draws the whole surface. There is no scripting layer in the core.

## Embedding NSH in a GPUI app

The [`nsh-platform-gpui` crate](https://nsh.dev/docs/gpui) provides `AppView`, a GPUI view that hosts one NSH engine. GPUI keeps the window, menus and notifications. NSH handles the content inside the view, and each commit reaches GPUI's main thread as one closure.

This example is from the NSH documentation. `my_app` stands for your own crate:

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

The backend uses GPUI Fast. Check that your app's GPUI types come from a compatible version before adding it.

The documented [differences from the native backends](https://nsh.dev/docs/gpui#differences) include:

- `filter: blur()`, `backdropFilter` and `mixBlendMode` are not drawn.
- Text stays upright inside rotated views.
- Video plays only on Linux.
- Custom accessibility actions are not passed on.

## Counter example in TSX and Rust

A shortened version of the NSH [getting started](https://nsh.dev/docs/getting-started) app:

```tsx
import { mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";

function App() {
  const count = signal(0);
  return (
    <View class="flex-1 items-center justify-center gap-4 bg-background">
      <Text class="text-3xl font-semibold text-foreground">{count()}</Text>
      <View
        onPress={() => count.update((c) => c + 1)}
        role="button"
        class="rounded-(--radius) bg-primary px-5 py-3"
      >
        <Text class="text-lg text-primary-foreground">Tap</Text>
      </View>
    </View>
  );
}

mount(() => <Window id="main">{App}</Window>);
```

The same counter in GPUI with a gpui-kit button:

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

## NSH and GPUI Fast benchmarks

Longbridge's [nsh-perf-bench](https://github.com/longbridge/nsh-perf-bench) compares NSH's native backends with GPUI Fast. It does not test Zed's GPUI, and Longbridge maintains both projects under test.

The Linux run of October 21, 2026 used one pass on a Core i7-13700KF, with NSH on GTK 4:

| Scenario | NSH in Rust | GPUI Fast |
|---|---|---|
| 1,000 quote updates per second, CPU of one core | 18.0% | 20.2% |
| 20,000 quote updates per second, CPU of one core | 73.1% | 25.1% |
| 1,000 boxes animated each frame, CPU of one core | 39.9% | 14.8% |
| Tab switch to screen | 22.2 ms | 2.2 ms |

The macOS run of December 19, 2026 used NSH 0.10.1 and GPUI Fast 0.1.23 on an Apple M3. NSH reached its first frame sooner, at 167 to 201 ms against 225 to 242 ms. At 20,000 updates per second, NSH in Rust used 76.0% of a core and GPUI Fast 56.4%.

In both runs GPUI Fast used less CPU under the heaviest update load. At light load on Linux the two were close.

## Which one to choose

Choose standalone NSH if:

- you need iOS or Android as well as desktop
- you want native text fields on mobile, or TSX with hot updates
- you need to deliver [signed, sandboxed UI packages](https://nsh.dev/docs/signed-packages) after release

Choose GPUI if:

- the app is for desktop and the team writes Rust
- screens update thousands of items continuously
- you want the same drawing on every desktop

Choose NSH inside GPUI to add a TSX panel to an existing app. Test keyboard input, text editing and accessibility in one panel first.

Both are pre-1.0. For the GPUI route, see [getting started with gpui-starter](/docs/getting-started/) or the [gpui-starter architecture](/docs/architecture/). For a React-based native-controls alternative, read [GPUI vs One (OneFramework)](/blog/gpui-vs-oneframework/).
