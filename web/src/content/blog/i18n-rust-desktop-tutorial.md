---
title: "Rust i18n tutorial: translate a GPUI desktop app"
description: "Translate a Rust desktop app with rust-i18n: YAML locale files, variables, plurals, OS locale detection, runtime switching in GPUI, and tests for missing keys."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, GPUI, i18n, tutorial]
draft: false
---

To translate a Rust desktop app, put one YAML file per language in `locales/`, embed them with the `rust-i18n` crate, and look strings up by key when a view renders. Changing language is then one call plus a redraw. This is how [gpui-starter](https://github.com/freeoxide/gpui-starter) ships English and Simplified Chinese, and the code below comes from that repo.

The reference page is [Internationalization](/docs/i18n/). If you need plural and gender rules inside the translation files, see [Fluent in Rust](/blog/integrating-fluent-rust-i18n/), which this starter does not use.

## Add rust-i18n and the locale files

```toml
[dependencies]
rust-i18n = "4"
sys-locale = "0.3"
```

```tree
locales/
  en.yml
  zh-CN.yml
```

Load the folder at the crate root. `t!` expands to a macro that `i18n!` generates at `crate::`, so the call belongs in `src/lib.rs` or `src/main.rs`, not in a module:

```rust
rust_i18n::i18n!("locales", fallback = "en");
```

The files are read at compile time and embedded in the binary, so nothing ships next to the app.

## Write the YAML messages

Keys are the same in every file. Only the values change.

```yaml
# locales/en.yml
settings_title: "Settings"
about_version: "Version %{version}"
registration_form:
  name_label: "Full Name"
```

```yaml
# locales/zh-CN.yml
settings_title: "设置"
about_version: "版本 %{version}"
registration_form:
  name_label: "姓名"
```

`%{version}` is a placeholder. Nested keys are addressed with dots: `registration_form.name_label`. Keep whole sentences in one message, so a translator can move the placeholder to where their grammar needs it.

## Look up strings in a view

The starter wraps `t!` in two functions in `src/services/i18n.rs`:

```rust
pub fn localize(id: &str) -> String {
    rust_i18n::t!(id).to_string()
}

pub fn localize_with_args(id: &str, args: &[(&str, &str)]) -> String {
    let patterns: Vec<&str> = args.iter().map(|(name, _)| *name).collect();
    let values: Vec<String> = args.iter().map(|(_, value)| value.to_string()).collect();
    rust_i18n::replace_patterns(&rust_i18n::t!(id), &patterns, &values)
}
```

Call them while rendering:

```rust
div()
    .child(crate::i18n::localize("settings_title"))
    .child(crate::i18n::localize_with_args(
        "about_version",
        &[("version", env!("CARGO_PKG_VERSION"))],
    ))
```

Do not store the returned string in your view state. A stored string keeps the old language after a switch.

## Handle plurals

`rust-i18n` replaces placeholders. It has no plural rules, and neither does the starter: `canvas_items: "%{count} items"` reads "1 items" in English.

For languages with two forms, use two keys and choose in Rust:

```yaml
inbox_one: "%{count} message"
inbox_other: "%{count} messages"
```

```rust
let key = if count == 1 { "inbox_one" } else { "inbox_other" };
let text = crate::i18n::localize_with_args(key, &[("count", &count.to_string())]);
```

This breaks down for languages with more forms. CLDR lists six plural categories, and each language uses its own subset. If you plan to support Russian, Polish or Arabic, use Fluent or an ICU plural-rules crate instead of growing that `if`.

## Detect the OS locale

```rust
pub fn detect_system_locale() -> String {
    sys_locale::get_locale().unwrap_or_else(|| "en".to_string())
}
```

At startup, `src/app/init.rs` uses the saved locale if there is one and the OS locale otherwise.

The OS can return a longer tag than your file name. For a missing locale, `rust-i18n` drops the last part and tries again, then uses the fallback. `en-US` finds `en`. `zh-Hans-CN` tries `zh-Hans` and `zh`, never `zh-CN`, so it ends at English. Map such tags to your own file names before you call `set_locale`. The starter does not do this yet.

## Switch language at runtime

The core of `set_locale` in `src/services/locale.rs`:

```rust
pub fn set_locale(locale: &str, cx: &mut App) {
    rust_i18n::set_locale(locale);
    cx.set_global::<LocaleState>(LocaleState(SharedString::from(locale.to_string())));
    crate::app_state::update_config(cx, |config| {
        config.locale = Some(locale.to_string());
    });
    cx.refresh_windows();
}
```

It sets the global locale, records it for observers such as the menu bar, saves it to the config, and redraws every window. Views call `localize` as they render, so the new language appears on the next frame. The real function also passes the locale to `gpui-form` when that feature is on.

## Test for missing translations

A key missing from `zh-CN.yml` shows the English text. A key missing everywhere shows the key itself. Neither fails the build, so test for it.

`tests/qa_localization.rs` in the starter checks two things: both files have the same set of keys, and every string literal passed to `localize` exists in both.

```bash
cargo test --test qa_localization
```

## Add a language to gpui-starter

Copying `locales/en.yml` is not enough, because the starter validates the saved locale against a known list. The [i18n docs](/docs/i18n/) list the constant, the two validation sites and the three menus to update. Right-to-left layout is separate work: the root view moves the sidebar to the right for `ar`, `he`, `fa` and `ur`, and you still have to check every page yourself.
