---
title: "How GPUI renders: layout, scene, batches and GPU"
description: "GPUI 0.3.0 rendering explained from source: the layout, prepaint and paint phases, the Scene, primitive batching, the glyph atlas, and Metal, wgpu and D3D11."
date: 2026-06-05
updated: 2026-12-22
tags: [GPUI, rendering, deep-dive]
draft: false
---

GPUI draws a frame in two stages. On the CPU, elements go through layout, prepaint and paint, which fills a `Scene` with simple primitives such as quads, shadows and glyph sprites. A platform renderer then groups those primitives into batches and draws them on the GPU: Metal on macOS, wgpu on Linux and the web, and Direct3D 11 on Windows.

This post follows that path through the GPUI 0.3.0 source. File names refer to the published `gpui`, `gpui_platform_apple`, `gpui_renderer_wgpu` and `gpui_renderer_d3d11` crates.

## The three element phases

The `Element` trait has one method per phase. This element fills its bounds with red:

```rust
impl Element for RedBox {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = px(100.).into();
        style.size.height = px(40.).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _window: &mut Window,
        _cx: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        _cx: &mut App,
    ) {
        window.paint_quad(fill(bounds, rgb(0xff0000)));
    }
}
```

**Request layout** describes the element's style and children. GPUI passes them to [Taffy](https://github.com/DioxusLabs/taffy), which computes flexbox, grid and block layout. The returned `LayoutId` identifies the node.

**Prepaint** runs once bounds are known. Elements register hitboxes here and do work that depends on their final position.

**Paint** adds primitives to the window's `Scene`. Nothing has been sent to the GPU yet.

Most apps never implement `Element`. A `Render` view that returns `div()` goes through the same phases.

## What the Scene holds

`Scene` in `gpui/src/scene.rs` keeps one vector per primitive kind:

| Kind | Used for |
|---|---|
| Shadows | Box shadows |
| Quads | Backgrounds, borders, rounded corners |
| Paths | Arbitrary filled shapes |
| Underlines | Text underlines and strikethrough |
| Monochrome sprites | Glyphs and single-colour icons |
| Subpixel sprites | Glyphs with subpixel antialiasing, where the platform supports it |
| Polychrome sprites | Emoji and images |
| Surfaces | Platform video or pixel buffers |
| Native views | Platform views embedded in the window |

Each primitive carries a `DrawOrder`, a `u32`. GPUI assigns it from a `BoundsTree`. Overlapping primitives are guaranteed to draw in paint order, but a primitive only needs a new, higher order when sorting by kind would draw it before something it covers. Everything else can share an order, which keeps batches large.

## How batching works

`Scene::finish()` sorts each vector by draw order. `BatchIterator` then walks all of them together, takes the lowest order, and groups consecutive primitives of the same kind into a `PrimitiveBatch`. The renderer draws the quads in a batch as instances of one shape.

Sprite batches also split by `texture_id`, because sprites in different atlas textures cannot share a draw.

Colour does not break a batch. It is part of each quad's instance data, so a list with alternating row colours still batches. A batch ends when a different kind of primitive has to be drawn in between, or when sprites switch to another texture.

## What layers do

`window.paint_layer(...)` gives every primitive painted inside it the same draw order. They are then drawn by kind, shadows first, then quads, paths and so on. This helps batching when the contents do not depend on overlap within the layer. A layer is an ordering tool: it does not create a separate render pass or an offscreen texture.

## The platform renderers

| Platform | Renderer | Crate |
|---|---|---|
| macOS | Metal | `gpui_platform_apple` |
| Linux | wgpu, using Vulkan or OpenGL | `gpui_renderer_wgpu` |
| Web | wgpu, using WebGPU or WebGL2 | `gpui_renderer_wgpu` |
| Windows | Direct3D 11 | `gpui_renderer_d3d11` |

The Metal renderer in `metal_renderer.rs` builds a pipeline state for each primitive kind. Instance data is written into buffers taken from `InstanceBufferPool` and returned once the GPU finishes the frame. With unified memory the buffers are shared and write-combined, since the CPU only writes them.

Paths are not turned into triangles. As `path_winding.rs` describes, GPUI splits a path into tiles on the CPU, and the shader computes coverage per pixel from the curves in each tile.

## The glyph and image atlas

Glyphs and images are packed into shared textures. On macOS, `metal_atlas.rs` uses the `etagere` allocator, with `A8Unorm` textures for monochrome glyphs and `BGRA8Unorm` for colour. Textures start at 1024 by 1024 and can be as large as 16384 by 16384.

The first time a glyph appears at a given font, size, scale and subpixel offset, the platform text system rasterizes it and GPUI uploads the result. Later frames reuse the tile.

## How text is drawn

1. **Shaping** turns a string and its `TextRun` list into positioned glyphs. `shape_line` handles one line, and `shape_text` handles line breaks and wrapping.
2. **Caching** keeps the result. `LineLayoutCache` holds layouts from the previous and current frames, so text that did not change is not shaped again.
3. **Rasterization** fills the atlas. GPUI uses four horizontal subpixel variants per glyph (`SUBPIXEL_VARIANTS_X = 4`) and one vertical, so a glyph can be drawn close to its fractional x position.

To draw text from a custom element's `paint`:

```rust
let text: SharedString = "Hello, GPUI".into();
let run = TextRun {
    len: text.len(),
    font: window.text_style().font(),
    color: rgb(0xffffff).into(),
    ..Default::default()
};
let line = window.text_system().shape_line(text, px(16.), &[run], None);
line.paint(bounds.origin, px(20.), TextAlign::Left, None, window, cx).ok();
```

`len` counts UTF-8 bytes, not characters.

## When GPUI skips work

A window redraws when an entity it read during its last draw calls `cx.notify()`, or when the window is refreshed. By default that runs all three phases for the whole view tree.

A child view embedded with `.cached(style)` is the exception. If it is not dirty and its bounds and inherited text style are unchanged, GPUI replays the primitives it painted last time. For a complex view that rarely changes, this avoids render, layout and paint together.

To find out which phase is slow in your own app, measure it: [profiling a Rust desktop app](/blog/rust-desktop-performance-profiling/) covers the tools, and the [performance docs](/docs/performance/) cover the fixes.
