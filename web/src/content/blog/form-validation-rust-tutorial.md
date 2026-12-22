---
title: "Rust form validation in GPUI with koruma"
description: "Build a validated GPUI form with gpui-form and koruma: derive the model, sync inputs, show localized errors after submit, and write a custom validator."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, GPUI, forms, tutorial]
draft: false
---

To validate a form in a GPUI app, derive `GpuiForm` and `Koruma` on a struct, copy each input's value into the generated value holder, and call `validate()` when the user submits. This tutorial builds the registration form from [gpui-starter](https://github.com/freeoxide/gpui-starter), whose full source is `src/features/pages/form_page.rs`.

You need the `form` feature, which the default build enables. For a shorter reference, see the [forms docs](/docs/forms/).

## Dependencies

```toml
[dependencies]
koruma = "0.9"
koruma-collection = { version = "0.9", features = ["email", "phone-number", "url"] }
gpui-form = { package = "freeoxide-gpui-form", git = "https://github.com/hmziqagent/gpui-form", rev = "e967e8fa7127cd983f6fe9d524c839e00c92aa0e" }
```

The starter pins `gpui-form` to that commit so it builds against the same GPUI version as the rest of the app. Copy the pin from the current `Cargo.toml`, not from this page.

## Define the form struct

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

A `String` field is required. An `Option<String>` field may be empty, and is validated only when it has a value.

Despite its name, `koruma(fluent)` does not need `.ftl` files here. In this version of `gpui-form` it generates `rust-i18n` keys such as `registration_form.name_label`.

The derives generate three types you will use:

| Type | Purpose |
|---|---|
| `RegistrationFormFormValueHolder` | One `Option` per field, plus `validate()` and the label keys |
| `RegistrationFormFormFields` | One `Entity<InputState>` per field, named `name_input`, `email_input` and so on |
| `RegistrationFormFormComponents` | Functions that create each input |

The doubled `Form` in the names is correct: the struct name is `RegistrationForm`, and the macro appends `FormValueHolder`.

## Add labels and error messages

Put the text in `locales/en.yml`, with the same keys in `locales/zh-CN.yml`:

```yaml
registration_form:
  name_label: "Full Name"
  email_label: "Email"
validation:
  required: "This field is required."
  non_empty: "This field must not be empty."
  email: "Enter a valid email address."
  phone_number: "Enter a valid phone number."
  url: "Enter a valid URL."
```

The [i18n tutorial](/blog/i18n-rust-desktop-tutorial/) explains these files.

## Sync inputs to the value holder

Create each input in the page constructor and subscribe to its changes. An empty input becomes `None`, which triggers the required check:

```rust
fn subscribe_field(
    field: FormField,
    input: &Entity<InputState>,
    cx: &mut Context<Self>,
) -> Subscription {
    cx.subscribe(
        input,
        move |this: &mut FormPage, state: Entity<InputState>, event: &InputEvent, cx| {
            if let InputEvent::Change = event {
                let text = state.read(cx).value();
                let value = if text.is_empty() {
                    None
                } else {
                    Some(text.to_string())
                };
                field.set_on(&mut this.current_data, value);
                this.dirty = true;
                this.submitted = false;
            }
        },
    )
}
```

`FormField` is a small enum in the page, with one variant per field. Keep the returned `Subscription` in the view; dropping it stops the updates.

## Turn validation errors into messages

`validate()` returns an error value with one method per field, not a string map. `all()` lists every rule that failed for the field:

```rust
if let Some(e) = self.current_data.validate().err() {
    self.cached_errors[FormField::Email as usize] =
        field_error_keys(&e.email().all(), |v| match v {
            RegistrationFormFormValueHolderEmailKorumaValidator::RequiredValidation(_) => {
                "validation.required"
            }
            RegistrationFormFormValueHolderEmailKorumaValidator::EmailValidation(_) => {
                "validation.email"
            }
        });
    // ... one block per field
} else {
    self.cached_errors = Default::default();
}
```

The page caches keys, not translated text, and calls `crate::i18n::localize` when it renders. That is why the errors change language with the rest of the app.

## Show errors after the first submit

A form that opens covered in red is hard to use. The page keeps two flags:

- `touched` becomes true on the first submit.
- `dirty` becomes true on each edit.

```rust
if self.touched && self.dirty {
    self.recompute_validation();
}
```

This runs at the start of `render`. No errors appear before the first submit. After it, they update as the user types.

Each row uses `field()` from `gpui_kit::component::form`. The starter draws the message inside `description_fn`, so the description stays visible above the error:

```rust
field()
    .label(label_text)
    .required(required)
    .description_fn(move |_, _| {
        div()
            .child(description_text.clone())
            .when_some(error.clone(), |el, err| {
                el.child(div().text_color(danger).text_xs().child(err))
            })
    })
    .child(input_element)
```

The real code also marks the error with `Role::Alert` for screen readers. If you do not need the description at the same time, the shorter `field().error(message)` shows the error in its place.

## Handle submit

```rust
Button::new("submit")
    .primary()
    .label(crate::i18n::localize("form_submit"))
    .on_click(cx.listener(|this, _, window, cx| {
        this.touched = true;
        this.recompute_validation();
        let valid = this.cached_errors.iter().all(|e| e.is_none());
        if valid && this.agree_terms {
            this.submitted = true;
            window.push_notification(crate::i18n::localize("form_notification_submitted"), cx);
        }
        cx.notify();
    }))
```

The demo stops at a notification. Send the data to your backend here, and validate it again on the server.

## Combine validators

List several rules in one attribute. `validate()` runs them all, so the user sees every problem at once:

```rust
#[koruma(
    NonEmptyValidation::<_>::builder(),
    PhoneNumberValidation::<_>::builder()
)]
pub phone: String,
```

`koruma-collection` 0.9 also has length, numeric range, pattern, prefix, suffix, alphanumeric, IP address and credit card validators. Rules with options take builder calls, such as `RangeValidation::<_>::builder().min(18).max(120)`.

## Write a custom validator

Mark a struct with `#[validator]`, mark the field that holds the checked value, and implement `Validate`:

```rust
use koruma::{Validate, validator};

#[validator]
#[derive(Clone, Debug)]
pub struct UsernameValidation {
    #[koruma(value)]
    actual: String,
}

impl Validate<String> for UsernameValidation {
    fn validate(&self, value: &String) -> bool {
        value.chars().count() >= 3
            && value.chars().all(|c| c.is_alphanumeric() || c == '_')
    }
}
```

Use it like the built-in ones:

```rust
#[koruma(UsernameValidation::builder())]
pub username: String,
```

`validate` returns only true or false. For the message, add a key such as `validation.username` to each locale file, and a match arm for `UsernameValidation(_)` where you map errors to keys. If one rule needs two different messages, split it into two validators.

## Limits

- The rules are fixed by the struct. Checks across fields, such as matching passwords, are plain Rust in your submit handler.
- `validate()` is synchronous. Run a "username taken" check separately and store its result in the view.
- Macro errors can point at the struct instead of the cause. `cargo expand` shows the generated code.
