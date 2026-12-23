---
title: "Build a text editor in Rust with GPUI"
description: "Build a text editor in Rust with GPUI: use the ready-made Editor component, or write your own with a rope, shaped lines, IME input and grouped undo."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, text-editor, GPUI]
draft: false
---

There are two ways to put a text editor in a GPUI app. Use the `Editor` component from gpui-component, which already has syntax highlighting, search, folding and LSP hooks. Or write your own element on a rope buffer, which makes sense only if the editor itself is your product. Start with the component.

## Use the Editor component

```rust
use gpui_kit::component::input::{Editor, EditorState};
use gpui_kit::{AppContext as _, Context, Entity, IntoElement, Render, Window};

struct CodeView {
    editor: Entity<EditorState>,
}

impl CodeView {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let editor = cx.new(|cx| {
            EditorState::new(window, cx)
                .language("rust")
                .line_number(true)
                .folding(true)
                .default_value("fn main() {}\n")
        });
        Self { editor }
    }
}

impl Render for CodeView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Editor::new(&self.editor)
    }
}
```

Highlighting uses tree-sitter, and each language is a gpui-kit Cargo feature, such as `tree-sitter-rust`. In GPUI Starter, the `gallery` feature enables a set of them. Without the feature for a language, the editor still works and shows plain text.

The gallery has working examples in `src/gallery/sections/editor/`, including decorations, inlay hints and a workspace layout:

```sh
cargo run --features gallery
```

## Choose a buffer for a custom editor

A `String` is enough for a text field. In a large file, inserting near the start moves every byte after it.

| Structure | Strength | Cost |
|---|---|---|
| Gap buffer | Fast edits at one place | Moving the gap to a distant cursor copies text |
| Piece table | Original file stays unchanged | Lookup slows as edits add pieces, unless indexed by a tree |
| Rope | Edits and line lookup in logarithmic time | More complex, less contiguous memory |

[`ropey`](https://docs.rs/ropey) is a tested rope crate, and the one the `Editor` component uses. Cloning a rope is cheap, because clones share data. You can hand a snapshot to a background parser while the user keeps typing.

Be strict about units. Rust strings use byte offsets, platform text input uses UTF-16 offsets, and users move by grapheme cluster. Convert at the boundary, and keep one unit inside the buffer.

## Shape and paint lines

A custom editor implements GPUI's `Element` trait, or paints inside `canvas`. In both cases you shape each visible line, then paint it:

```rust
let run = TextRun {
    len: text.len(),
    font: style.font(),
    color: style.color,
    background_color: None,
    underline: None,
    strikethrough: None,
};
let line = window
    .text_system()
    .shape_line(text, font_size, &[run], None);
```

`text` is a `SharedString` and `style` is the current `window.text_style()`. The `ShapedLine` you get back converts between x positions and byte indices, which you need for cursor placement and mouse selection. Highlighting is a matter of passing several `TextRun` values whose lengths add up to the line length.

Work out the visible range from the scroll offset and line height, and shape only those lines. GPUI caches line layouts, so an unchanged line is cheap to shape again.

## Handle text input through the platform

Do not build text from raw key events. That breaks dead keys, emoji pickers and input methods for Chinese, Japanese and Korean.

Implement `EntityInputHandler` for your view, then register it during paint:

```rust
window.handle_input(
    &focus_handle,
    ElementInputHandler::new(bounds, entity.clone()),
    cx,
);
```

The trait covers committed text, marked text that is still being composed, and the selection range. GPUI's own `examples/input.rs` is a complete single-line version and the best starting point. Use actions and key bindings for commands such as copy, undo and cursor movement.

## Highlight off the main thread

Tree-sitter updates an existing syntax tree after an edit, instead of parsing the whole file. Even so, a first parse of a large file takes time:

1. Clone the rope and send it to `cx.background_executor()`.
2. Parse it there, using the previous tree.
3. When the result returns, apply it only if the buffer version has not changed.
4. Until then, draw with the old highlights.

## Group undo steps

One undo per character is not useful. Group consecutive typing, and start a new group after a pause, a cursor jump or a different kind of edit. `UndoHistory<T>` in `gpui_kit::base` does the timed grouping:

```rust
use gpui_kit::base::UndoHistory;

let mut history: UndoHistory<Edit> = UndoHistory::new()
    .max_undos(1000)
    .group_interval(Duration::from_millis(500));
```

`Edit` is your type. Store the range, the old text and the new text, plus the selection before and after, so undo also puts the cursor back. This history belongs to the document. It is separate from the template's app-wide [undo stack](/docs/undo-redo/).

## Plan for large files

- Load the file on the background executor and show progress.
- Watch for very long lines. A minified file can be one line of several megabytes, and shaping it whole is slow. Shape only the visible part.
- Turn off highlighting and wrapping above a size limit, and tell the user.
- Save to a temporary file and rename it over the original, so a crash cannot leave half a file.

## Related pages

- [Performance](/docs/performance/)
- [GPUI rendering pipeline](/blog/gpui-rendering-pipeline-deep-dive/)
- [Build a note-taking app in Rust](/blog/building-note-taking-app-rust/)
