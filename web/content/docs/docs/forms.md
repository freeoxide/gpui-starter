---
title: Forms
description: Validated forms with gpui-form and koruma
---

## Overview

gpui-starter includes a working registration form that demonstrates:

- **gpui-form**: derive macros that generate form UI and state management
- **koruma**: validation rules with composable builders
- **rust-i18n**: localized error messages via `crate::i18n::localize`

The form is in `src/features/pages/form_page.rs`.

## Defining a form model

The `RegistrationForm` struct derives multiple macros:

```rust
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

## Validation rules

The following validators from `koruma-collection` are used:

| Validator | Purpose | Example |
|-----------|---------|---------|
| `NonEmptyValidation` | Requires non-empty input | Name, password |
| `EmailValidation` | Validates email format | `user@example.com` |
| `PhoneNumberValidation` | Validates phone format | `(555) 123-4567` |
| `UrlValidation` | Validates URL format | `https://example.com` |

In the `#[koruma(...)]` attribute, validators are written as builder chains (`NonEmptyValidation::<_>::builder()`); chain option setters on the builder when a validator needs configuration.

## Localized validation messages

Field labels and descriptions resolve through `localize(field_kind.label_key())` / `localize(field_kind.description_key())`, and validation errors resolve from cached message keys with `crate::i18n::localize` in the current locale.

Labels are defined as keys in the YAML locale files (`locales/en.yml`, `locales/zh-CN.yml`):

```yaml
registration_form:
  name_label: "Full Name"
  email_label: "Email"
  email_description: "We'll never share your email with anyone else."
```

## Building the form UI

Use `gpui-component`'s `v_form()` and `field()` builders:

```rust
v_form()
    .label_width(px(160.))
    .child(
        field()
            .label(crate::i18n::localize(FormField::Name.label_key()))
            .required(true)
            .description_fn({
                // closure that renders description + errors
            })
            .child(Input::new(&self.fields.name_input)),
    )
```

## Handling submission

Validate on submit and show errors or success:

```rust
Button::new("submit")
    .primary()
    .label(crate::i18n::localize("form_submit"))
    .on_click(cx.listener(|this, _, window, cx| {
        this.touched = true;
        let valid = this.current_data.validate().is_ok();
        if valid && this.agree_terms {
            this.submitted = true;
            window.push_notification(crate::i18n::localize("form_notification_submitted"), cx);
        }
    }))
```

Validation runs via `self.current_data.validate()` which returns `Result<(), ValidationErrors>`. Errors are then extracted per field and displayed inline.
