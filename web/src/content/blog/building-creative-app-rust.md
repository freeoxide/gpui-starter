---
title: "Build Creative Apps in Rust: Canvas, Images and Audio"
description: "How to build drawing, image and audio tools in Rust with GPUI: canvas painting, brush strokes on a bitmap, undo snapshots, and real-time audio output."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, creative, GPUI]
draft: false
---

GPUI can host a drawing, image or audio tool in Rust. Vector content goes through `canvas()` and `window.paint_path`, bitmaps through `window.paint_image`, and audio through a separate callback thread fed by a lock-free buffer. GPUI Starter contains working versions of each behind Cargo features.

| Feature flag | What it shows | Source |
|---|---|---|
| `image-editor` | Brush, filters, undo, export | `src/features/pages/image_editor/` |
| `infinite-canvas` | Pan, zoom and shapes | `src/features/pages/infinite_canvas/` |
| `shader-canvas` | `wgpu` shaders in a GPUI view | `src/features/pages/shaders/` |
| `audio`, `waveform` | Decoding, playback, waveform display | `src/services/audio/` |

Run one with `cargo run --features image-editor`, or all of them with `cargo run --features full`.

## Draw vector content with canvas

`canvas` takes two closures. The first runs at prepaint and can return data. The second paints. This one draws a freehand stroke from points stored relative to the canvas:

```rust
use gpui_kit::{Hsla, IntoElement, PathBuilder, Pixels, Point, Styled as _, canvas, px};

fn stroke(points: Vec<Point<Pixels>>, color: Hsla) -> impl IntoElement {
    canvas(
        |_bounds, _window, _cx| (),
        move |bounds, _, window, _cx| {
            let Some((first, rest)) = points.split_first() else { return };
            let mut path = PathBuilder::stroke(px(3.));
            path.move_to(bounds.origin + *first);
            for point in rest {
                path.line_to(bounds.origin + *point);
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size_full()
}
```

Paths are rebuilt whenever the element paints. Once a drawing has many finished strokes, bake them into a bitmap and keep only the active stroke as a path.

## Capture pointer input

Put mouse handlers on a `div` around the canvas. `MouseMoveEvent::dragging()` is true while the left button is held.

```rust
div()
    .size_full()
    .on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, cx| {
        this.begin_stroke(event.position);
        cx.notify();
    }))
    .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
        if event.dragging() {
            this.extend_stroke(event.position);
            cx.notify();
        }
    }))
    .child(stroke(self.points.clone(), self.color))
```

Event positions are in window coordinates. Subtract the canvas origin, then undo pan and zoom, before you store a point. Also end the stroke on `on_mouse_up_out`, or releasing the button outside the canvas leaves it open.

## Paint a bitmap

`window.paint_image` draws an `Arc<RenderImage>`. `RenderImage` expects BGRA pixels, while the `image` crate produces RGBA, so swap the red and blue channels first. `rgba_to_render` in `src/ui/canvas/scene.rs` does this.

Create a new `RenderImage` only when pixels change. Each one gets its own id in the GPU texture atlas, so building one per frame uploads the whole image per frame.

For brushes, mouse events arrive too far apart to stamp once per event. `stamp_line` in `image_editor/bake.rs` fills the gap by placing a circle every half radius along the line between two positions.

## Undo with snapshots or commands

There are two common designs:

- **Snapshots** store the image before and after each edit. They work for any operation, including lossy filters, and cost memory.
- **Commands** store parameters and an inverse. They are small, but each operation needs a correct inverse.

The image editor uses snapshots. `EditorHistory` in `image_editor/history.rs` keeps up to 40 entries within a 256 MiB pixel budget, and shares unchanged images through `Arc<RgbaImage>`. Commit one entry per completed stroke, not one per mouse event. The [undo and redo page](/docs/undo-redo/) covers the app-wide stack, which is separate and handles only theme mode changes.

## Keep audio off the UI thread

An audio callback must return before the device runs out of samples. In that callback, do not allocate, lock a contended mutex, read files or log.

The `audio` feature uses `cpal` for output and `symphonia` for decoding. `fill_buffer` in `src/services/audio/output.rs` writes samples to the device buffer. For meters and waveforms, the `waveform` feature sends samples through an `rtrb` ring buffer, and the UI side reads them and runs the FFT with `rustfft`.

## Run filters in the background

Clone the `Arc` holding the image, process it on `cx.background_executor()`, and swap in the result:

```rust
let source = self.image.clone();
self.filter_task = Some(cx.spawn(async move |this, cx| {
    let output = cx
        .background_executor()
        .spawn(async move { apply_blur(&source) })
        .await;
    this.update(cx, |this, cx| {
        this.image = Arc::new(output);
        cx.notify();
    })
    .ok();
}));
```

Replacing `filter_task` drops the previous task, so its result is not applied. A CPU loop that has already started keeps running until it returns. The editor's `apply_filters_until` checks for cancellation inside the loop for that reason.

## Limits to know first

- Canvas and shader content has no accessibility nodes, so screen readers cannot see it. Provide the same actions through ordinary controls.
- The editor's preview and its export use different renderers, and they are not pixel-identical.
- Embedded `wgpu` frames are read back to the CPU and drawn as an image, because GPUI does not expose its own device.
- GPUI has no plugin host or color management layer. For a digital audio workstation or a print workflow, plan to add those yourself.

## Related pages

- [Performance](/docs/performance/)
- [Undo and redo](/docs/undo-redo/)
- [Architecture](/docs/architecture/)
