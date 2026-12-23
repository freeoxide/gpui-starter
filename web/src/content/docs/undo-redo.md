---
title: "Undo and redo in GPUI: a command-pattern stack"
label: Undo and redo
description: "How the gpui-starter undo stack records, reverses and replays app actions in Rust, how the Edit menu uses it, and how to add your own undoable action."
---

The undo stack (`src/services/undo_stack.rs`) is a command-pattern history for reversible app actions. Today it records one action: switching between light and dark mode. Text inputs keep their own undo history.

When the user performs a recorded action, the stack stores the before and after values. Undo pops the latest entry, applies its inverse, and moves the entry to the redo stack. Redo does the reverse.

Undo and Redo are in the Edit menu and the command palette. The app binds no keyboard shortcut to either. For how GPUI globals work, see [Architecture](/docs/architecture/).

## Data model

The stack is a GPUI global named `UndoState`.

```rust
#[derive(Clone, Debug, Default)]
pub struct UndoState {
    pub past: Vec<UndoEntry>,
    pub future: Vec<UndoEntry>,
    pub applying: bool,
    pub last_rejected: Option<String>,
}
```

| Field | Purpose |
|-------|---------|
| `past` | Entries available for undo. The last element is the most recent. |
| `future` | Entries available for redo. The last element is the most recently undone. |
| `applying` | Set while an undo or redo is being applied. `record` ignores calls while it is `true`. |
| `last_rejected` | Reason the last undo or redo found its stack empty: `"nothing to undo"` or `"nothing to redo"`. |

Each entry:

```rust
#[derive(Clone, Debug)]
pub struct UndoEntry {
    pub label: String,
    pub undo_label: String,
    pub redo_label: String,
    pub created_at: AppTimestamp,
    pub kind: UndoKind,
}
```

- `label` and `created_at` of the latest `past` entry appear on the Diagnostics page.
- `undo_label` and `redo_label` are returned by `can_undo` and `can_redo`. The menus show the localized "Undo" and "Redo" labels instead.
- `kind` is the typed payload that tells the system how to apply the inverse and forward operations.

### UndoKind

```rust
#[derive(Clone, Debug)]
pub enum UndoKind {
    ThemeMode { before: ThemeMode, after: ThemeMode },
}
```

Each variant stores both states, so the inverse and forward operations have what they need.

## Initialization

Call `undo_stack::initialize(cx)` at app startup, as `src/app/init.rs` does. It installs the `UndoState` global and marks the `undo_stack` capability as supported and enabled.

## Recording an action

`set_theme_mode` records the change. `set_theme_mode_with_record` with `record` set to `false` does not.

Both are in `src/services/theme.rs`:

```rust
pub fn set_theme_mode(mode: ThemeMode, cx: &mut App) {
    set_theme_mode_with_record(mode, true, cx);
}

pub fn set_theme_mode_with_record(mode: ThemeMode, record: bool, cx: &mut App) {
    let before = cx.theme().mode;
    // why: kit 0.7 change() re-applies the registered theme and refreshes all windows itself.
    gpui_kit::component::Theme::change(mode, None, cx);
    if record {
        crate::undo_stack::record_theme_mode_change(before, mode, cx);
    }
}
```

The Appearance menu, the Settings page, and the `ThemeLight` and `ThemeDark` commands call `set_theme_mode`, so they record. Picking a named theme from the Theme menu does not record. Undo and redo apply the change with `record` set to `false`, which stops the change from recording itself.

`record_theme_mode_change` does nothing when `before == after`. Selecting the current mode adds no entry.

`UndoModel::record` ignores the call while `applying` is set. Otherwise it pushes the entry onto `past`, clears `future`, and resets `last_rejected`. Clearing `future` means a new action after an undo discards the redo history.

## Undo and redo

```rust
undo_stack::undo(cx); // returns bool
undo_stack::redo(cx); // returns bool
```

Both return `false` and set `last_rejected` when their stack is empty. Otherwise `undo` pops `past`, sets `applying`, calls `apply_inverse`, clears `applying`, and pushes the entry onto `future`. `redo` does the same with `apply_forward` and `past`.

```rust
fn apply_inverse(kind: &UndoKind, cx: &mut App) {
    match kind {
        UndoKind::ThemeMode { before, .. } => {
            crate::services::theme::set_theme_mode_with_record(*before, false, cx)
        }
    }
}
```

`apply_forward` is the same, using `after`.

## Menu integration

The Edit menu items are built in `src/shell/menus.rs`. Their enabled state comes from `commands::availability`:

```rust
MenuItem::action(
    crate::i18n::localize("menu_edit_undo"),
    ExecuteCommand(CommandId::Undo),
)
.disabled(!commands::availability(CommandId::Undo, cx).enabled),
```

In `src/services/commands.rs`, the availability check reads the stack:

```rust
CommandId::Undo => {
    let undo = crate::undo_stack::can_undo(cx);
    CommandAvailability {
        enabled: undo.is_some(),
        disabled_reason: disabled_reason("command_reason_no_undo", undo.is_none()),
    }
}
```

With an empty stack, the reason is "No undo available" (`locales/en.yml`). Redo uses `command_reason_no_redo`.

Selecting the item runs `commands::execute`, which calls `undo_stack::undo(cx)` and ignores the result.

`menus::init` observes `UndoState` and rebuilds the menu bar on every change, so the enabled states stay current.

## Command palette integration

Undo and Redo are entries in the `REGISTRY` table in `src/services/commands.rs`. Their availability matches the menu. The palette opens with `Cmd+K` on macOS and `Ctrl+K` on other platforms (`TOGGLE_SEARCH` in `src/services/keys.rs`). See [Command Launcher](/docs/command-launcher/).

To run them from code:

```rust
commands::execute(CommandId::Undo, cx);
commands::execute(CommandId::Redo, cx);
```

## Reading the state

```rust
let state = undo_stack::snapshot(cx);

if let Some(label) = undo_stack::can_undo(cx) {
    println!("Can undo: {}", label);
}
if let Some(label) = undo_stack::can_redo(cx) {
    println!("Can redo: {}", label);
}
```

All three take `&App`. `snapshot` clones both stacks in full. `can_undo` and `can_redo` clone one label. The Diagnostics page shows both stack sizes, the latest entry's label and timestamp, and `last_rejected`.

## Extending with new actions

A new reversible action needs four changes.

### Step 1: Add an UndoKind variant

In `src/services/undo_stack.rs`:

```rust
#[derive(Clone, Debug)]
pub enum UndoKind {
    ThemeMode { before: ThemeMode, after: ThemeMode },
    LocaleChange { before: String, after: String },
}
```

### Step 2: Add a record function

Follow `record_theme_mode_change`. The labels in this file are plain English strings, because the menus use localized labels instead:

```rust
pub fn record_locale_change(before: String, after: String, cx: &mut App) {
    if before == after {
        return;
    }
    let state = cx.default_global::<UndoState>();
    let mut model = UndoModel::from_state(std::mem::take(state));
    model.record(UndoEntry {
        label: "Switch Language".to_string(),
        undo_label: "Undo Language Switch".to_string(),
        redo_label: "Redo Language Switch".to_string(),
        created_at: AppTimestamp::now(),
        kind: UndoKind::LocaleChange { before, after },
    });
    *state = model.into_state();
}
```

### Step 3: Handle apply and reverse

Add an arm to `apply_inverse` that uses `before`, and one to `apply_forward` that uses `after`. `set_locale` in `src/services/locale.rs` does not record, so both arms can call it:

```rust
UndoKind::LocaleChange { before, .. } => crate::services::locale::set_locale(before, cx),
```

If your setter does record, the `applying` guard drops the nested `record` call during an undo or redo.

### Step 4: Call the record function

At the place the action starts (menu handler, button, or command), read the old value before you change it:

```rust
let before = current_locale(cx).to_string();
set_locale("zh-CN", cx);
undo_stack::record_locale_change(before, "zh-CN".to_string(), cx);
```

## Testing

`src/services/undo_stack.test.rs` has plain `#[test]`s for these cases:

- Recording clears the redo history.
- Records made while `applying` is set are ignored.
- `pop_undo` and `pop_redo` on an empty stack return `None` and set `last_rejected`.
- An undo followed by a redo restores the entry.

`undo_and_redo_replay_a_recorded_theme_change` in the same file runs under `#[gpui_kit::test]` and checks the theme after each step. Test new variants the same way. See [Testing](/docs/testing/) for the harness.

## Design constraints

- **No size limit.** `past` and `future` grow without bound. For high-frequency actions such as text editing or canvas drawing, add a cap in `UndoModel::record`.
- **One stack for the whole app.** There is no per-window or per-document scope. For multiple documents, key the stack by document ID.
- **Synchronous apply.** `apply_inverse` and `apply_forward` run on the main thread. For async work, record the entry after the work completes.
