---
question: "How does the first-run setup and onboarding work?"
description: "On first launch the home page shows a setup panel for language and native notifications. It returns on each launch until you click Finish setup."
category: "Features"
order: 15
---

On first launch, the home page shows a setup panel with a locale picker and a native notifications switch. The panel appears on every launch until the user clicks "Finish setup". It also returns after a reset, or when `state.json` is missing or quarantined.

## How detection works

The flag is `first_run_completed` in `AppConfig` (`src/state/config_store.rs`). It defaults to `false`. Settings are saved to `state.json` in the platform config directory, resolved with the `directories` crate.

- If `state.json` does not exist, the app writes the defaults and the panel shows.
- If `state.json` is larger than 1 MiB, fails to parse, or has a newer `version`, the app renames it to `state.json.bad` and loads the defaults. The panel shows again.

## Public API

`src/services/first_run.rs` has three functions:

- `is_pending(cx)` returns true until setup is finished.
- `complete(cx)` sets the flag and saves through the debounced writer (300 ms).
- `reset(cx)` clears the flag.

## What the user sees

The panel is in `HomePage::render` in `src/features/pages/home.rs`, below the home buttons. It is at most 520px wide and has three parts:

1. Locale: buttons for English and 简体中文. The active locale is highlighted.
2. Native notifications switch.
3. Finish setup button. It calls `first_run::complete`, and the panel hides on the next render.

Locale and notification changes apply as soon as they are made. Finish setup only hides the panel. Ignoring the panel is fine.

The locale buttons call `services::locale::set_locale`, and the switch calls `notifications::set_native_notifications_enabled`. The Settings page calls the same functions. The switch needs the `notifications` feature, which is in the `standard` default set. Without it the switch shows but does nothing.

## Adding steps

Add a child to the `first-run-setup` `v_flex()` inside the `.when(first_run_pending, ...)` branch of `HomePage::render`.

If a step saves a new `AppConfig` field, give it `#[serde(default)]`. Without that attribute, an existing `state.json` can fail to parse. The app then moves the file to `state.json.bad` and resets all settings.

## Resetting the flag

The diagnostics page has a "Reset First-Run" button that calls `first_run::reset`. Its "First Run Pending" row shows the current flag. To reset from code:

```rust
crate::first_run::reset(cx);
```
