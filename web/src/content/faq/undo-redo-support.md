---
question: "How do I implement undo and redo in my GPUI app?"
description: "gpui-starter ships an undo stack in src/services/undo_stack.rs. Add an UndoKind variant, record each change, and handle it in both apply functions."
category: "Features"
order: 12
---

Add a variant to `UndoKind` in `src/services/undo_stack.rs`, record each change, and handle the variant in `apply_inverse` and `apply_forward`. gpui-starter ships the stack, the menu items and the commands. Only light and dark theme mode changes are recorded today. Undo and Redo are in the Edit menu and the command palette. No keyboard shortcut is bound to either. Text inputs have their own undo.

## How it works

The stack is the `UndoState` GPUI global, with two vectors:

- `past` holds the entries undo can revert. Recording an entry pushes it onto `past` and clears `future`, so a new change discards the redo history.
- `future` holds the entries redo can replay. Undo moves an entry from `past` to `future`; redo moves it back.

Each `UndoEntry` stores an `UndoKind` with the before and after values, menu labels, and a `created_at` timestamp.

Undo and redo set the `applying` flag while they run the inverse or forward action. `UndoModel::record` ignores calls made while the flag is set, so the action does not record itself.

## Adding an undoable action

1. Add a variant to `UndoKind` in `src/services/undo_stack.rs`.
2. Add a `record_*` function that builds an `UndoEntry` and pushes it through `UndoModel::record`.
3. Add arms to `apply_inverse` and `apply_forward`. Each arm calls a setter that does not record.
4. Call the record function where the change happens.

The [Undo and Redo](/docs/undo-redo/) page has code for each step.

## Menus and diagnostics

`src/shell/menus.rs` enables Undo and Redo from `commands::availability`, so an item is disabled while its stack is empty. The menu rebuilds whenever `UndoState` changes.

The [Diagnostics](/docs/diagnostics/) page shows both stack sizes and `last_rejected`, which holds `"nothing to undo"` or `"nothing to redo"` after an undo or redo finds its stack empty.

## Limits

- Switching between named themes, such as Tokyo Night, is not recorded. Only light and dark mode are.
- The stacks have no size limit and grow for the life of the app. If you record frequent actions such as text edits, cap `past` in `UndoModel::record`.
- Apply runs synchronously. For async work, record the entry after the work completes.

## Related

- [Keyboard shortcuts](/faq/keyboard-shortcuts/)
- [Theme system](/docs/themes/)
