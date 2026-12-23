---
title: "Undo and redo in Rust desktop apps with GPUI"
description: "Implement undo and redo in Rust with two stacks and an enum of reversible changes, then connect it to a GPUI menu and shortcut. Based on gpui-starter code."
date: 2026-05-15
updated: 2026-12-22
tags: [Rust, GPUI, desktop]
draft: false
---

To add undo and redo to a Rust app, keep two stacks. Record each change on `past` with its before and after values. Undo moves the last entry to `future` and applies the before value; redo does the reverse. A new change clears `future`.

[gpui-starter](https://github.com/freeoxide/gpui-starter) implements this in `src/services/undo_stack.rs`. It records one kind of change today, theme mode, and is meant to be extended. The [undo and redo docs](/docs/undo-redo/) are the short reference.

## Describe changes as an enum

Store what changed, not a copy of the whole app:

```rust
#[derive(Clone, Debug)]
pub enum UndoKind {
    ThemeMode { before: ThemeMode, after: ThemeMode },
}

fn apply_inverse(kind: &UndoKind, cx: &mut App) {
    match kind {
        UndoKind::ThemeMode { before, .. } => {
            crate::services::theme::set_theme_mode_with_record(*before, false, cx)
        }
    }
}
```

`apply_forward` is the same with `after`. When you add a variant, both functions stop compiling until you handle it, so neither direction can be forgotten.

## Keep two stacks

```rust
#[derive(Clone, Debug, Default)]
pub struct UndoState {
    pub past: Vec<UndoEntry>,
    pub future: Vec<UndoEntry>,
    pub applying: bool,
    pub last_rejected: Option<String>,
}

impl Global for UndoState {}
```

An `UndoEntry` holds the `UndoKind`, a timestamp and labels such as "Undo Theme Switch". `UndoState` is a GPUI global, so there is one history for the app.

Recording is a push and a clear:

```rust
fn record(&mut self, entry: UndoEntry) {
    if self.applying {
        return;
    }
    self.past.push(entry);
    self.future.clear();
    self.last_rejected = None;
}
```

## Do not record the undo itself

Undo calls the same setter the user's action called. If that setter always records, undo adds a new entry and clears the redo stack.

The starter prevents this twice. `set_theme_mode_with_record` takes a `record` flag, which undo passes as `false`. The `applying` field is true while an entry is being applied, and `record` ignores calls during that time.

## Skip changes that change nothing

Choosing dark mode when it is already dark should not create an entry, or the user presses undo and sees no effect:

```rust
pub fn record_theme_mode_change(before: ThemeMode, after: ThemeMode, cx: &mut App) {
    if before == after {
        return;
    }
    // ...
}
```

## Limit the history

The starter has no limit, because theme changes are tiny and rare. If you record frequent or large changes, add one. This is an example, not starter code:

```rust
const MAX_UNDO_HISTORY: usize = 200;

if self.past.len() >= MAX_UNDO_HISTORY {
    self.past.remove(0);
}
self.past.push(entry);
```

`Vec::remove(0)` moves every remaining item. That is fine at 200; use a `VecDeque` for a much larger limit.

## Group continuous changes

Dragging a slider can produce a change per frame, and users expect one undo for the whole drag. Save the value when the drag starts, and record a single entry when it ends. For typing, merge edits that arrive close together.

## Add undo to the menu and command palette

`undo(cx)` and `redo(cx)` return whether anything happened. `can_undo(cx)` and `can_redo(cx)` return `Option<String>`: the label of the next entry, or `None` when the stack is empty.

In the starter, both commands are in the Edit menu and the command palette (`Cmd+K` on macOS, `Ctrl+K` on Linux and Windows). With an empty stack, the palette disables the command and shows "No undo available".

## Bind Ctrl+Z

The starter does not bind a keyboard shortcut to app-level undo. In GPUI you add one with `bind_keys`, using your own action:

```rust
actions!(my_app, [Undo, Redo]);

cx.bind_keys([
    KeyBinding::new("secondary-z", Undo, None),
    KeyBinding::new("secondary-shift-z", Redo, None),
]);
```

`secondary` is Cmd on macOS and Ctrl elsewhere. Text inputs have their own undo, so test that the shortcut still edits text when an input is focused. The [command palette tutorial](/blog/command-palette-rust-tutorial/) covers actions in more detail.

## Add another undoable change

1. Add a variant to `UndoKind` with `before` and `after`.
2. Handle it in `apply_inverse` and `apply_forward`, calling a setter that does not record.
3. Write a `record_..._change` function that skips equal values.
4. Call it where the user makes the change.

Some actions should not go through this stack. A sent request or a deleted file cannot be reversed by restoring a value; ask for confirmation or use a trash folder. Large documents usually need their own history, because an app-wide stack would mix edits from different files.
