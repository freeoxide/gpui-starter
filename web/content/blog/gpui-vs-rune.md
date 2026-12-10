---
title: "GPUI vs Rune: what the \"Rune > GPUI\" posts leave out"
description: "Rune is a new Rust GPU UI framework with retained springs and headless agent tooling. GPUI is the framework Zed ships on. Measured results, missing benchmarks, and how to choose."
date: 2026-12-08T10:00:00Z
tags: [Rust, GPUI, comparison, Rune]
draft: false
---

Launch-week posts claim Rune is smoother than GPUI, or that Rune is the framework GPUI should have been. Sentiment and demos do not settle those claims. Underneath the hype sit concrete differences: a different animation model, headless verification, and Android support that GPUI lacks. Both frameworks remain pre-1.0, and public Rune-versus-GPUI numbers come only from internal studies with narrow scopes. This post stays with the engineering tradeoffs.

## What Rune is

Rune is an MIT-licensed Rust UI framework from Anomaly. The repository was created on October 22, 2026. As of December 8, 2026, it has no tagged releases and the core crate is version 0.0.1. The supported way to use it is a git dependency pinned to a dev revision, plus a `[patch.crates-io]` block mirroring Rune's vendored forks (winit, wgpu-hal, naga, parley_engine, sctk-adwaita, tiny-skia-path, and AccessKit adapters; check the pinned rev's Cargo.toml). If that sounds like a lot of pin management, it is. The repository ships a `check_rune_pins.py` script precisely because the pins are easy to get wrong.

It targets macOS, Windows, Linux, iOS, Android, and the web. Desktop and Android are marked built. iOS is in progress. The web target is experimental.

The framework is not a GPUI fork. Anomaly's own research note argues against forking GPUI and describes Rune as a fresh modular stack.

## The architecture

Rune apps keep state in a plain Rust struct. A view function takes `&State` and returns a keyed element tree:

```rust
fn view(s: &State, _: &mut Cx<State>) -> El {
    let label = text(if s.on { "Lights on" } else { "Lights off" });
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
        .size(38.0, 22.0)
        .motion(motion::SNAPPY)
        .on_press(|s: &mut State| s.on = !s.on)
        .child(knob)
}
```

Trimmed from the README for length: theme fills and outer wrapper omitted.

Handlers are queued and run between frames with `&mut State`. There are no entities to lease and no `cx.notify()`. Layout is Taffy 0.15, text is Parley with HarfRust and skrifa, and painting is a single instanced 128-byte uber-quad pipeline. macOS uses a native Metal backend. Other platforms use wgpu.

The headline feature is animation. Springs are retained analytic tracks, not values sampled by re-running the view. When a spring is retargeted, it keeps its exact position and velocity. Layout animates per edge. Exiting elements stay mounted until they settle. This is closer to SwiftUI's model than to a frame-by-frame animation helper.

The other differentiator is headless verification. Every app can run on a deterministic virtual clock without a display server. `--snap` renders PNGs, `--tree` dumps the element and accessibility trees, `--script` replays input, and `--trace` emits motion traces. The pitch to coding agents is explicit: generate UI, render it headlessly, inspect the tree, and verify the result in CI.

## Latest features

As of December 8, 2026:

- Retained analytic springs keep exact position and velocity when retargeted; layout animates per edge, and exiting elements stay mounted until they settle.
- Headless runs use a deterministic virtual clock: `--snap` renders PNGs, `--tree` dumps element and accessibility trees, `--script` replays input, and `--trace` emits motion traces.
- Layout and text use Taffy 0.15 with Parley, HarfRust, and skrifa on every platform.
- Painting goes through a single instanced 128-byte uber-quad pipeline, with a native Metal backend on macOS and wgpu elsewhere.
- Platform status in December 2026: desktop and Android built, iOS in progress, web experimental.
- `rune-kit` ships components in-tree, and function-body hot patching is built; the sub-50 ms token reload target is not.

## The GPUI side

GPUI is Zed's framework. It is Apache-2.0, published on crates.io, and at 0.2.2 when this was written. It uses entities owned by the app context, views that implement `Render`, and a Tailwind-like Rust styling API. The renderer batches a small primitive set and draws through Metal on macOS, DirectX 11 on Windows, and wgpu on Linux and the web.

GPUI is pre-1.0 and changes often, but it has something Rune does not: a production reference. Zed and Delta run on it every day. The text stack, the editor, and the accessibility work have been exercised at scale.

## Performance: no clean bake-off

There is no independent, same-machine, same-workload Rune-versus-GPUI benchmark that I could find. What exists is Rune's own internal study and a memory-floor comparison.

Rune's study measures thread CPU per drawn frame on a 12-core M2 Max, headless at scale 2, with GPU execution and presentation excluded. Median frame times were 1.16 ms for agent-client scroll, 1.14 ms for streaming, 3.44 ms for typing, and 0.56 ms for team-chat scroll. Those are good numbers. The same study also found resize and card-open paths missing the 8.3 ms budget for 120 Hz: team-chat resize had a p50 of 18.4 ms and 241 of 336 frames over budget, and task-board card-open had a p95 of 25.5 ms. The authors attribute the misses to rebuilding too much, not to Taffy or text shaping.

The memory comparison is a single Windows machine on one day. A Rune hello window used 22.2 MB private working set on an Intel Iris Xe and 69.6 MB on an RTX 3080 Ti. GPUI's hello used 37.5 MB and 31.9 MB. Most of the RTX gap is the bare D3D12 driver footprint, not framework code. Treat that figure as a data point, not a ranking.

Internal numbers leave no universal winner. Both frameworks target a 120 Hz-class desktop feel and publish credible results for some workloads, with gaps varying by scene. Any sentence that starts with "Rune is faster than GPUI" needs a workload, a machine, and a pinned revision.

## Motion and agent tooling

Rune's motion model is the strongest reason to pick it. Retained springs with velocity-preserving retargets, per-edge layout animation, presence transitions, and reduced-motion fallbacks are core. GPUI has animation elements and spring helpers, but Rune's implementation is more ambitious and more deeply integrated into layout and paint.

Headless verification is the second reason. If your workflow is agent-generated UI, Rune gives the agent a way to check its own work: render a PNG, dump the tree, replay input, compare traces. GPUI has a test-support feature and headless test contexts, but it does not ship an agent-oriented CLI that does the same thing.

Those advantages coincide with the least-proven parts of the framework. Rune's PLAN.md still marks a general render thread and rope-backed editing for multi-megabyte files as targets. The current frame path is single-threaded. Hot reload exists for function bodies, but the sub-50 ms token reload target is not built.

## Platform reach and distribution

Rune's platform edge is Android. GPUI has macOS, Windows, Linux, web, and experimental iOS; it does not document an Android target. Rune has Android built, with a Kotlin/JNI host, and iOS in progress. Its web target is experimental but real, with WebGPU and an optional WebGL2 fallback.

Distribution is GPUI's edge. `cargo add gpui` gives you a versioned crate. Rune makes you pin a dev revision and mirror its patched forks in your workspace. Every Rune bump is a review of the patch list. Pin review becomes a recurring operational cost for teams that want boring upgrades.

The licenses differ too. GPUI is Apache-2.0. Rune's workspace is MIT, but the vendored forks keep their upstream licenses, so a redistribution review is on you.

## A decision table

| Dimension | Rune | GPUI |
|---|---|---|
| Status | No releases, crate 0.0.1, pin a dev rev | 0.2.2 on crates.io, pre-1.0 |
| License | MIT workspace, vendored forks vary | Apache-2.0 |
| Platforms | macOS, Windows, Linux, iOS in progress, Android, experimental web | macOS, Windows, Linux, web, experimental iOS |
| Rendering | Own Metal backend on macOS, wgpu elsewhere | Metal, DirectX 11, wgpu |
| Layout and text | Taffy 0.15, Parley/HarfRust/skrifa everywhere | Taffy, platform text systems |
| State model | Plain state, view function, queued handlers | Entities, views, `cx.notify()` |
| Animation | Retained analytic springs, velocity-preserving retargets | Animation elements and spring helpers |
| Agent tooling | Headless PNG/tree/script/trace on a virtual clock | Test-support contexts, no agent CLI |
| Production proof | Anomaly's own apps, weeks old | Zed and Delta, years of use |
| Components | `rune-kit` in-tree | Core is widgetless; gpui-kit/community |
| Hot reload | Function-body patch, about 1-8 s today; 50 ms target | Subsecond behind a feature |
| Upgrade cost | Git pin plus a patch block for vendored forks | Cargo version |

## Which one should you pick?

Pick Rune if spring motion and presence are part of the product's feel, if Android or a first-class overlay/tray shell is on the roadmap, or if your coding agents need headless verification as part of the loop. Budget for pin management and API churn. The framework is moving quickly and does not take pull requests; bug reports go through issues.

Pick GPUI if you want a crates.io dependency, editor-grade text infrastructure, and the confidence that comes from Zed and Delta running the same renderer. Accept the entity model, the pre-1.0 breaking changes, and the fact that text editing, focus, and accessibility are yours to assemble.

Pick neither blindly for a regulated or decade-lifespan product without a prototype on your target operating systems. Both are pre-1.0. Rune additionally has no release line at all, and its headline agent and animation features are still being finished.

Carry the risk your team can absorb for a year: missing platform reach, or missing distribution discipline. Rune trades distribution discipline for motion and agent-verifiable UI. GPUI trades platform reach for production proof and a conventional crate ecosystem.

For primary sources, read the [Rune repository](https://github.com/anomalyco/rune), its [architecture](https://github.com/anomalyco/rune/blob/dev/ARCHITECTURE.md) and [plan](https://github.com/anomalyco/rune/blob/dev/PLAN.md), and the [GPUI repository](https://github.com/zed-industries/gpui). The [gpui-starter architecture docs](/docs/architecture/) cover the GPUI side of this site.
