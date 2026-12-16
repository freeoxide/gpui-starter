---
question: "How do I add multi-language support and i18n to a Rust desktop app?"
description: "gpui-starter uses the rust-i18n crate with YAML locale files for translations with runtime language switching."
category: "Features"
order: 7
---

gpui-starter uses `rust-i18n` with YAML locale files under `locales/` for both message resolution and runtime locale switching. English (`en`) and Simplified Chinese (`zh-CN`) are included out of the box.

## Why rust-i18n YAML, not hand-rolled maps

Messages are YAML key/value pairs embedded at compile time by `rust_i18n::i18n!("locales", fallback = "en")`, with `%{name}`-style interpolation via `localize_with_args()`:

```yaml
home_title: "Welcome to GPUI Starter"
about_version: "Version %{version}"
```

## Translation file structure

Strings live in YAML files under `locales/`:

```
locales/
├── en.yml
└── zh-CN.yml
```

Both files should define the same keys. A key missing from the active locale falls back to English (the configured fallback); a key missing from every locale renders the raw key name in the UI.

## Using translations in views

The `localize()` helper from `src/services/i18n.rs` resolves messages to the current locale:

```rust
// Simple lookup
crate::i18n::localize("home_title")

// With variables
crate::services::i18n::localize_with_args("about_version", &[("version", "1.2.3")])
```

For form validation labels and descriptions, resolve the key the field kind reports with `localize(field_kind.label_key())` and `localize(field_kind.description_key())`. See the [forms documentation](/docs/forms/) for the full setup.

## Runtime language switching

Languages switch without restarting the app. Select a new locale through the settings view or the app menu Language submenu (which calls `app::set_locale`). The change propagates immediately because `localize()` resolves through rust-i18n on every call rather than caching strings at startup.

The supported locales are the `LOCALE_EN` / `LOCALE_ZH_CN` constants in `src/app/locale.rs`, switched at runtime with `rust_i18n::set_locale` (wrapped by `app::set_locale`):

```rust
pub const LOCALE_EN: &str = "en";
pub const LOCALE_ZH_CN: &str = "zh-CN";
```

## Adding a new language

1. Copy the English file as a starting point:

```bash
cp locales/en.yml locales/ja.yml
```

2. Translate every value in the new YAML file. Do not change the keys, only the values.

3. Add a `LOCALE_JA` constant, a language selector button in `src/features/pages/settings/mod.rs` calling `app::set_locale("ja", cx)`, and a `settings_language_japanese` entry in each locale file for the new locale.

4. Register the locale in `KNOWN_LOCALES` (`src/state/config_validation.rs`) — unknown locales reset to `en` on load via `normalized()` in `src/state/config_store.rs` — then rebuild. The `rust_i18n::i18n!("locales", fallback = "en")` macro in `src/lib.rs` embeds every YAML file under `locales/` at compile time.

The full step-by-step walkthrough is in the [i18n documentation](/docs/i18n/).

## How this fits into the app architecture

The i18n layer sits between the view code and the domain logic. Views call `localize()` at render time with the current locale context. Domain types never touch translations directly. Mixing display concerns into domain logic makes testing harder and prevents reuse across different UI configurations, so they stay separate. The [architecture guide](/docs/architecture/) covers this layer separation in detail.

## Further reading

- The [state management patterns](/blog/rust-desktop-state-management/) post explains how locale state integrates with GPUI's entity system.
- The [scaling GPUI to production](/blog/scaling-gpui-prototype-to-production/) post covers i18n in a larger app architecture.
- If you are coming from Electron, the [Electron to Rust migration guide](/blog/migrating-electron-to-rust/) covers replacing `i18next` with rust-i18n.
