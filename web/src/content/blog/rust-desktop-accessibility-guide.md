---
title: "Rust Desktop Accessibility: GPUI and AccessKit"
description: "Make a Rust desktop app work with screen readers and keyboards: GPUI roles and labels, AccessKit trees and actions, focus order, contrast, and testing."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, accessibility, guide]
draft: false
---

GPUI 0.3 builds a screen reader tree from your elements through [AccessKit](https://accesskit.dev/). An element joins the tree when it has both an `.id(...)` and a `.role(...)`. Add a label, make the control focusable, and test it with a real screen reader. You do not need to build AccessKit nodes by hand unless you write a custom widget or your own UI framework.

About 1.3 billion people, or 16% of the world's population, live with a significant disability, according to the [WHO](https://www.who.int/news-room/fact-sheets/detail/disability-and-health). Some software also has legal requirements. In the EU, [Directive 2019/882](https://eur-lex.europa.eu/eli/dir/2019/882/oj) applies to listed products and consumer services from 28 June 2025. Check whether yours is covered.

## How the tree reaches a screen reader

AccessKit is a Rust library that sits between a UI toolkit and the system accessibility API:

| Platform | System API | Screen reader to test with |
|---|---|---|
| macOS | NSAccessibility | VoiceOver |
| Windows | UI Automation | Narrator, NVDA |
| Linux | AT-SPI | Orca |

The toolkit sends a tree of nodes. Each has a role, a name, and state such as a value or a checked flag. The screen reader sends actions back, such as click, focus or increment.

GPUI turns the bridge on per window, when assistive technology connects. The browser build has no bridge.

## Give an element a role and a label

```rust
use gpui_kit::Role;

div()
    .id("save")
    .role(Role::Button)
    .aria_label("Save document")
    .focusable()
    .tab_stop(true)
    .on_click(cx.listener(|this, _, _, cx| this.save(cx)))
    .child(save_icon())
```

`on_click` covers mouse clicks, keyboard activation on the focused element, and the click action from a screen reader. gpui-component's `Button` already does this work, so prefer it over a custom `div`.

Plain text children do not create nodes. Wrap text that must be read in the `text!` macro, or give the container a label.

State has its own methods. Set the ones that apply:

| Method | Use |
|---|---|
| `aria_toggled` | Checkbox or switch state |
| `aria_selected` | Selected tab, row or option |
| `aria_expanded` | Open or closed section |
| `aria_numeric_value`, `aria_min_numeric_value`, `aria_max_numeric_value` | Slider, progress, spin button |
| `aria_level` | Heading level |
| `aria_position_in_set`, `aria_size_of_set` | "3 of 40" in a virtualized list |

The last row matters for `uniform_list`, where off-screen rows are never created, so a screen reader cannot count them.

### Handle other actions

A slider or stepper should respond to increment and decrement requests:

```rust
.on_a11y_action(AccessibleAction::Increment, {
    let this = cx.entity().downgrade();
    move |_, _, cx| {
        this.update(cx, |this, cx| {
            this.count += 1;
            cx.notify();
        })
        .ok();
    }
})
```

GPUI's own `examples/a11y.rs` shows buttons, a switch, a spin button and a list. The [GPUI accessibility guide](https://gpui.rs/docs/app/accessibility/) covers the full API.

## Use the helpers in GPUI Starter

`src/services/accessibility.rs` adds a trait with two shortcuts:

```rust
use gpui_kit::{Role, accesskit::Live};

use crate::services::accessibility::A11yExt as _;

div().id("inbox").a11y(Role::List, "Notifications");
div()
    .id("form-result")
    .a11y(Role::Status, message)
    .a11y_live(Live::Polite);
```

`a11y` sets the role and label together. `a11y_live` marks a live region, which is announced when it changes without moving focus. Use `Polite` for results and counts. Do not put a clock, a progress percentage or streaming text in a live region, or it will talk without pause.

The template imports AccessKit as `gpui_kit::accesskit`. Do not add `accesskit` to `Cargo.toml` separately, because types from a different version do not match GPUI's.

The [diagnostics page](/docs/diagnostics/) shows whether the bridge is ready or active.

### Known gaps

- Title bar window buttons and panel resize handles have no roles.
- Tab does not reach sidebar items. Screen reader activation works on them.
- Form labels are not linked to inputs. Inputs carry their own `aria_label`.
- Menu items with a checkmark do not report the checked state.
- Canvas and shader content is invisible to screen readers.

The current list is under Known limits in `docs/decisions.md` in the repository.

## Make everything work from the keyboard

- **Reach:** Tab and Shift+Tab visit each control in reading order. Use `.tab_stop(true)`, and `.tab_index(n)` only when the visual order needs it.
- **Composite widgets:** a list, tree or tab bar is one tab stop. Arrow keys move inside it.
- **Focus ring:** style `.focus_visible(...)` so focus is clear for keyboard users. Never hide it without a replacement.
- **Dialogs:** move focus in on open, keep it inside, close on Escape, and return focus to the control that opened the dialog.
- **Removed elements:** if the focused row is deleted, focus a neighbour.

Move focus in code with `window.focus(&handle, cx)`, `window.focus_next(cx)` and `window.focus_prev(cx)`.

## Check color and text size

[WCAG 2.1](https://www.w3.org/TR/WCAG21/#contrast-minimum) level AA asks for a contrast ratio of 4.5:1 for normal text, and 3:1 for large text, which means 18 point, or 14 point bold. Interface parts such as input borders and focus rings need [3:1](https://www.w3.org/TR/WCAG21/#non-text-contrast). WCAG is written for the web, but the ratios work for any screen.

Check every theme you ship, including muted and disabled text. GPUI Starter has 24 [themes](/docs/themes/), and changing one color token can break another theme.

Do not use color as the only signal. Add text or an icon to a red error border.

## Test it

You can check roles in unit tests. `src/services/accessibility.test.rs` builds an element and asserts on its role and label. A test cannot tell you whether the result makes sense when spoken, so do this by hand on each platform:

1. Put the mouse away and finish the main task with the keyboard.
2. Turn on the screen reader and do the task again. On macOS, Cmd+F5 toggles VoiceOver. On Windows, Win+Ctrl+Enter toggles Narrator.
3. Check that each control says its name, role and state, and that errors are announced.
4. Try the largest text size you support, and look for clipped labels.

## Work with AccessKit directly

You need the raw API for a toolkit without AccessKit support, or for a custom-painted widget with parts that are not elements. In accesskit 0.24, a node is created from a role and then changed with setters:

```rust
use accesskit::{Action, Node, NodeId, Role, Tree, TreeId, TreeUpdate};

const WINDOW: NodeId = NodeId(0);
const SAVE: NodeId = NodeId(1);

fn initial_tree() -> TreeUpdate {
    let mut window = Node::new(Role::Window);
    window.set_children(vec![SAVE]);

    let mut save = Node::new(Role::Button);
    save.set_label("Save document");
    save.add_action(Action::Click);
    save.add_action(Action::Focus);

    TreeUpdate {
        nodes: vec![(WINDOW, window), (SAVE, save)],
        tree: Some(Tree::new(WINDOW)),
        tree_id: TreeId::ROOT,
        focus: SAVE,
    }
}
```

Later updates contain only the nodes that changed, but each of those must be complete. Every update also states which node has focus. Keep ids stable between updates, because a screen reader treats a new id as a new object. Actions arrive as an `ActionRequest` with the target node, and your code must apply them and send an update.

In GPUI, `a11y_synthetic_children` is the equivalent for a custom-painted element: it lets one element add extra nodes to the tree.

## Related pages

- [Forms](/docs/forms/)
- [Themes](/docs/themes/)
- [Testing](/docs/testing/)
