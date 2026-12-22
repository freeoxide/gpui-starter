# Accessibility Checklist

Check every UI change against this list before merge.

## Keyboard And Focus

- Every interactive control is reachable by keyboard alone, in visual reading order.
- Focus is visible on every control, including icon-only buttons.
- Escape closes transient surfaces such as dialogs and returns focus predictably. In the launcher, Escape dismisses the window.

## Semantics And Labels

- Every icon-only action has a text label or tooltip.
- Form controls have clear labels and helper or error text.
- Button text names the action, not "OK" or "Click".

## Color And Contrast

- Body text meets WCAG AA contrast against its background.
- Muted text stays readable in light and dark themes.
- Do not signal state by color alone. Add a text or icon cue.

## Motion And Feedback

- Transitions are subtle and never block interaction.
- Async work shows a loading or progress state.
- Background task completion and failure show in the status bar or notifications.

## Screen Reader / Platform Bridge

gpui's AccessKit integration is the bridge: NSAccessibility on macOS, UI Automation on Windows, AT-SPI on Linux. The wasm build has no bridge, so accessibility is inactive there.

- An element is announced only with both an `.id(...)` and a role. Focusable elements also call `track_focus`.
- Text children produce no accessibility node. Give text-bearing containers a label, or render the text as a labeled node (heading, paragraph, list item).
- The shell exposes a main region, sidebar navigation, a page title heading, and a status bar (`Role::Status`).
- State changes the user must hear go through polite live regions: command palette selection and result count, form results, errors, notification counts, and tour steps. The tour card announces "Step n of m: title"; its dots carry no node. Nothing that changes per frame is live.
- Call `accessibility::refresh` at App level. Called inside a window update, it reports that window as inactive. Shell rendering notices when assistive technology connects or disconnects and defers a refresh.
- The Diagnostics page shows the bridge state and capability registry as labeled list items.

Known gaps sit in gpui-component and gpui, or need app-side contract changes:

- Title bar window controls (minimize, maximize, close) and resizable-panel drag handles have no accessibility semantics.
- Sidebar items are not keyboard-focusable. Assistive-tech activation works, but Tab does not reach them. A tab stop on the app wrapper would change mouse-focus transfer and Tab-order contracts.
- Form fields have no label-to-input association. Inputs carry explicit `aria_label`s, and error text is a nearby labeled alert.
- Popup menu items with a checkmark expose checked state only visually. `menu_with_check` has no `aria_toggled`.
- A button's dropdown menu cannot expose `aria_expanded`; its open state is internal to the component.
- Leaf text inside labeled containers, such as chat and response bodies, is summarized by the container label, not read verbatim.

## Manual QA Passes

The automated tests check code and docs, not live assistive-tech behavior. Each OS needs a person:

- macOS: keyboard-only walkthrough of the launcher, sidebar, settings, and notifications, then a VoiceOver pass over the same surfaces.
- Windows: keyboard-only walkthrough and menu traversal, then Narrator.
- Linux: keyboard-only walkthrough and menu traversal, then Orca.

The keyboard-only rows in `docs/qa-matrix.md` cover the keyboard pass.

## Done Criteria

- Every item passes or has an explicit tracked exception.
- Each exception names an owner, scope, and follow-up milestone.
