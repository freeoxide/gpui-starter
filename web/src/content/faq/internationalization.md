---
question: "How do I add i18n to a Rust desktop app?"
description: "Put strings in locales/<code>.yml and look them up with crate::i18n::localize. gpui-starter uses rust-i18n and switches language without a restart."
category: "Features"
order: 7
---

Put each language's strings in a YAML file under `locales/` and look them up with `crate::i18n::localize`. gpui-starter does this with the rust-i18n crate. The app switches language without a restart. Root builds ship English (`en`) and Simplified Chinese (`zh-CN`). Generated projects include `zh-CN` only when the `locale-zh` module is selected.

```tree
locales/
├── en.yml
└── zh-CN.yml
```

## Look up a string

```yaml
home_title: "Welcome to GPUI Starter"
about_version: "Version %{version}"
```

```rust
crate::i18n::localize("home_title")
crate::i18n::localize_with_args("about_version", &[("version", "1.2.3")])
```

Both functions are in `src/services/i18n.rs`. A key missing from the active locale falls back to `en`. A key missing from every locale renders as the raw key. Form field labels and descriptions resolve the same way, for example `localize(field_kind.label_key())`. See the [forms documentation](/docs/forms/).

## Switch language at runtime

The settings view and the first-run choices on the home page call `locale::set_locale`. It updates the saved config and refreshes open windows. The app menu's Language submenu also switches language.

## Add a language

1. Copy `locales/en.yml` to `locales/<code>.yml` and translate every value. Keep the keys. Each file needs the same key set as `en.yml`.
2. Add a `LOCALE_<CODE>` constant in `src/foundation/identity.rs`. Add it to `KNOWN_LOCALES` in `src/state/config_validation.rs` and to the check in `AppConfig::normalized()` in `src/state/config_store.rs`. Without these, a saved locale resets to `en` on load.
3. Add the language to the menu in `src/shell/menus.rs`, to the Settings buttons in `src/features/pages/settings/mod.rs`, and to the first-run choices in `src/features/pages/home.rs`.
4. Rebuild. The `rust_i18n::i18n!` call in `src/lib.rs` embeds every file in `locales/` at compile time.

The [i18n documentation](/docs/i18n/) has the full walkthrough.
