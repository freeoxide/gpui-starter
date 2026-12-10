---
title: "GPUI vs Expo Exact: agent-native apps vs a desktop renderer"
description: "Expo Exact is a pre-alpha, all-platform framework built around a new Contract language and baked plans. GPUI is a production-proven Rust renderer. They overlap less than the launch posts suggest."
date: 2026-12-10T18:00:00Z
tags: [Rust, GPUI, comparison, Expo, Exact]
draft: false
---

Expo Exact is the most interesting framework launch of the last month, and it is easy to misread. It is not a React Native successor, and it is not a React framework with a new renderer. It is a compiler and a runtime for a new UI language called Contract, with per-platform native hosts and an agent-first workflow. Expo continues to ship React Native. Exact is a separate bet.

GPUI is also easy to misread in this comparison. It is not an all-platform app framework. It is a Rust desktop and web renderer, proven in Zed and Delta, with a custom GPU pipeline and no native control layer. The two overlap on Linux and Windows, where Exact uses its own Ink painter, but they are solving different problems.

## What Expo Exact is

Exact is MIT-licensed and maintained by Expo (650 Industries). Charlie Cheever previewed it on November 9, 2026. The repository was created on November 2. As of December 10, there are no releases and no tags. The README says there is no packaged release, API stability guarantee, or backwards-compatibility layer; you build from a checkout with pinned Rust and Bun 1.4.2.

The app is written in Contract, a typed, indentation-based language for UI, state, and actions. Business logic lives behind a typed seam in TypeScript, in Rust, or in declared HTTP/GraphQL reads with no JavaScript engine at all. The Contract compiler runs syntax, types, analysis, and lowering passes, then produces a binary plan of tables and bytecode. Constant data and the first frame's layout can be baked into the plan at build time, so the first pixel does not need app JavaScript.

Each host executes the plan differently:

- Web: a real DOM with an approximately 20 KB runtime. No virtual DOM, no hydration.
- iOS: UIKit views and native controls.
- macOS: AppKit.
- Android: hardware-accelerated Canvas and Material 3 styling, with native text fields and dialogs.
- Linux and Windows: Exact's own Ink painter, GPU or CPU.

Only paint and transforms interpolate in transitions. General layout animation (width, padding, radius) is deferred, and there are no layout springs. A first iOS build takes 10 to 15 minutes with pinned Rust, Bun 1.4.2, and Xcode SDKs. Signed OTA can ship plans and assets plus one module type on Apple, Linux, and Android; Windows OTA and mixed TS+Rust OTA are not implemented.

That is the key architectural difference from GPUI. GPUI has one renderer and draws every pixel itself. Exact compiles one app to many hosts and uses each host's native toolkit where it can, falling back to Ink where there is no assumed toolkit.

## The agent-native claim

The agent story is structural, not a marketing wrapper. Exact exposes one driver with the same ten operations on every host. Time is seekable in driven mode, so a test or an agent can advance the clock and take a screenshot without racing a timer. A single `verify` command builds the app, runs tests, checks accessibility trees and dynamic-type overflow on hosts where those checks exist (Windows and Android layout/a11y checks are still pending), and returns a structured report.

Motionary ported a 70-component catalog to Exact in November 2026 and filed ten issues in two days; nine were fixed within one or two days. That is the best evidence for the current state: the surface is real, bugs are frequent, and the team fixes them quickly. The port covered iOS, macOS, and web. It did not prove Android or Windows parity.

## The GPUI side

GPUI is Apache-2.0, maintained by Zed Industries, and at 0.3.0 on crates.io as of December 9, 2026. It is pre-1.0 with breaking changes, but it has years of production use in Zed and Delta. It draws through Metal on macOS, DirectX 11 on Windows, and wgpu on Linux and the web. Layout is flexbox and grid through Taffy. Text comes from the platform text systems. Accessibility goes through AccessKit. There is no JavaScript tier and no native control layer.

GPUI's compiler is Rust. Exact's compiler is Contract. That is the shortest way to explain the difference in developer experience.

## The comparison

| Dimension | Expo Exact | GPUI |
|---|---|---|
| Status | Pre-alpha, no releases, build from checkout | 0.3.0 on crates.io, pre-1.0, production-proven |
| License | MIT | Apache-2.0 |
| UI language | Contract DSL | Rust |
| Logic | TypeScript, Rust, or zero-JS HTTP/GraphQL | Rust |
| Web rendering | Real DOM, ~20 KB runtime | GPUI renderer on WebAssembly |
| Native rendering | UIKit, AppKit, HWUI, Ink per host | One custom GPU renderer |
| Platforms | Web, iOS, macOS, Android, Linux; Windows early | macOS, Windows, Linux, web; experimental iOS |
| State | Contract state, derive, actions; typed data seam | Rust state, entities, `cx.notify()` |
| Layout / text | Web-standard CSS on web; patched Taffy natively; paint/transform transitions only; general layout animation deferred | Taffy flex/grid; platform text systems |
| Tooling | Bun and Rust checkout; `verify`, agent driver, seekable clock | Cargo, test-support, inspector |
| Ecosystem | More than 60 first-party `@exact/*` packages overall, 42 on Android and 11 on Windows as of December 2026; no RN/Flutter plugins | Rust crates, gpui-kit, community components |
| Maturity risk | Very high; API changes daily | High; pre-1.0 but battle-tested |

## Performance: budgets versus evidence

Exact's performance numbers are mostly budgets. The 100 ms p50 cold start and 100 ms save-to-present figures are internal rules checked in CI on Expo's workloads, not guarantees for every app. Expo's vendor benchmarks show strong results on its own fixtures, including a Pokédex comparison that is neck and neck with Astro and ahead of Next.js and SvelteKit, and a web build of 26 KB versus React 19's 81 KB.

The strongest third-party measurement is from Kazutoyo in November 2026. A small weather app built in Exact, SwiftUI, and Expo/React Native produced iOS release IPAs of 11.7 MB for Exact, 19.0 MB for Expo/RN, and 0.25 MB for SwiftUI. Warm launch to first UI was 350 ms for Exact, 333 ms for SwiftUI, and 333 ms for Expo/RN. At small-app scale, Exact is within a frame of SwiftUI on startup and less than two-thirds of the React Native size.

There is no Exact-versus-GPUI benchmark. The only direct statement is Cheever's: Ink, GPUI, and egui perform about the same for users, with Ink starting a bit faster but using more GPU and peak memory. That is a qualitative vendor remark with no workload or hardware attached. Do not turn it into frame times.

GPUI's performance evidence is also not a cross-framework benchmark. It is the fact that Zed and Delta run on it every day, plus a documented 120 fps design goal. That is a different kind of confidence: less comparable, more battle-tested.

## What the code looks like

A complete Exact counter from the Contract guide:

```contract
component Counter
  state count = 0
  action increment
    count = count + 1
  action reset
    count = 0
  view
    column gap=12
      text `Count: ${count}` role="heading" aria-level=1 testId="count"
      row gap=8
        button press=increment testId="increment"
          text "Add one"
        button press=reset testId="reset"
          text "Reset"
```

Notice what is not there: colors, fonts, sizes. The button is a real platform button unless the app says otherwise. That is the native-feel bet.

A GPUI counter for contrast:

```rust
impl Render for Counter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(div().text_xl().child(format!("Count: {}", self.count)))
            .child(
                div()
                    .id("increment")
                    .px_4()
                    .py_2()
                    .bg(cx.theme().primary)
                    .text_color(cx.theme().primary_foreground)
                    .rounded(cx.theme().radius)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.count += 1;
                        cx.notify();
                    }))
                    .child("Add one"),
            )
    }
}
```

The first app delegates presentation to the host. The second app owns every pixel.

## Which one should you pick?

Pick Exact if you are building a greenfield consumer app or website plus companion mobile apps, if agent-assisted authoring with a teaching compiler is a first-class workflow, and if real native controls on iOS, Android, and the web matter. Accept pre-alpha status, a checkout-based build, daily API churn, uneven platform parity, and the absence of React Native or Flutter plugins. Pin a commit before you quote any behavior.

Pick GPUI if you are building a Rust desktop or web tool where text, scrolling, and custom drawing dominate, if you want a versioned crate and a production reference, and if you are willing to draw your own controls. Accept pre-1.0 breaking changes and a smaller component ecosystem.

Pick neither yet if you need a stable API, a plugin ecosystem, accessibility certification, or a store-ready release on every platform. Exact is not there, and GPUI is not an all-platform app framework. For mainstream cross-platform mobile, React Native and Expo remain the safer choices. For desktop tools, GPUI is the more proven bet.

The useful way to read this comparison is not "which framework wins." It is "which layer of the stack do you want to own?" Exact owns the compiler and delegates the host. GPUI owns the renderer and delegates nothing. Both are coherent. They just produce different apps.

For primary sources, read the [Exact documentation](https://exact.expo.dev/), the [Contract guide](https://exact.expo.dev/learn/contract-for-humans), and the [Exact repository](https://github.com/expo/exact). For the GPUI side, see the [GPUI repository](https://github.com/zed-industries/gpui) and the [gpui-starter architecture docs](/docs/architecture/).