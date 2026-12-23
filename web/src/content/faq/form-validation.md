---
question: "How do I add form validation in a GPUI Rust app?"
description: "Derive GpuiForm and Koruma on a struct and add a #[koruma(...)] rule to each field. Call validate() on submit and show the localized errors per field."
category: "Features"
order: 8
---

Derive `GpuiForm` and `Koruma` on a struct, add a `#[koruma(...)]` rule to each field, and call `validate()` on submit. gpui-starter does this with two crates. `gpui-form` derives the form state and input bindings from a struct. `koruma` runs validation rules on the field values. Error messages go through `crate::i18n::localize`, so they follow the active locale.

The example form is in `src/features/pages/form_page.rs`. It is compiled with the `form` feature, which the `standard` and `full` sets include.

## Defining a form with validation

```rust
use gpui_form::GpuiForm;
use koruma::Koruma;
use koruma_collection::{
    collection::NonEmptyValidation,
    format::{EmailValidation, PhoneNumberValidation, UrlValidation},
};

#[derive(Clone, Debug, Default, GpuiForm, Koruma)]
#[gpui_form(koruma(fluent))]
pub struct RegistrationForm {
    #[gpui_form(component(input))]
    #[koruma(NonEmptyValidation::<_>::builder())]
    pub name: String,

    #[gpui_form(component(input))]
    #[koruma(EmailValidation::<_>::builder())]
    pub email: String,

    #[gpui_form(component(input))]
    #[koruma(NonEmptyValidation::<_>::builder())]
    pub password: String,

    #[gpui_form(component(input))]
    #[koruma(PhoneNumberValidation::<_>::builder())]
    pub phone: String,

    #[gpui_form(component(input))]
    #[koruma(UrlValidation::<_>::builder())]
    pub website: Option<String>,
}
```

`GpuiForm` creates the input entities and the value holder. `Koruma` generates `validate()`, which returns an error that lists the failed rules for each field. Attach a rule to a field with `#[koruma(...)]` and a builder chain such as `NonEmptyValidation::<_>::builder()`.

## Built-in validators

Validators come from `koruma-collection`. The root `Cargo.toml` enables its `email`, `phone-number` and `url` features. Enable them in any project that uses the format validators.

- `NonEmptyValidation` (`koruma_collection::collection`) rejects an empty value. A value of spaces passes.
- `EmailValidation` (`koruma_collection::format`) checks the address syntax.
- `PhoneNumberValidation` (`koruma_collection::format`) parses the value and checks that it is valid. The validator sets no default country, so write the number with a leading `+` and its country code.
- `UrlValidation` (`koruma_collection::format`) accepts anything `url::Url::parse` accepts, including `mailto:` and other schemes.

The crate also has length, IP address and credit card validators.

## How validation and rendering connect

`GpuiForm` generates `RegistrationFormFormFields`, which holds an `Entity<InputState>` per field. Create these in the page constructor and subscribe to `InputEvent::Change`. The value holder stores an `Option<String>` per field, so an empty input maps to `None`.

Validation runs on submit. Errors stay hidden until the first submit. After that, the page re-validates on each edit, while `touched` and `dirty` are both set.

Submit has three outcomes:

- Valid, with terms checked: the success message appears and `form_notification_submitted` is shown.
- Valid, terms not checked: `form_notification_agree_terms` is shown.
- Invalid: `form_notification_fix_errors` is shown and the field errors render.

The terms checkbox is a plain `agree_terms` flag, not a validated field.

## Inline errors per field

Each failed rule maps to a message key, such as `validation.email` or `validation.non_empty`. The page localizes those keys when it renders the field. Several errors on one field are joined with newlines.

The keys live under `validation:` in `locales/en.yml`. Add new keys to every file in `locales/`.

## Localized labels and descriptions

The example's `FormField` enum returns the label key and the description key for each field. Descriptions are keys such as `registration_form.name_description`, defined in the locale files. The page passes both keys to `localize`.

## Where to go next

- [Forms](/docs/forms/): the form wiring and submit flow.
- [i18n](/docs/i18n/): adding locales and translation keys.
- [Notifications](/docs/notifications/): the `push_notification` API.
- [Form validation tutorial](/blog/form-validation-rust-tutorial/): builds a custom validator step by step.
