---
title: "GPUI form validation with gpui-form and koruma"
label: Forms
description: "Build validated forms in a Rust GPUI app with gpui-form and koruma: the form model, input state, validation timing, localized errors, and submit handling."
---

gpui-starter includes a working registration form in `src/features/pages/form_page.rs`. To build your own, derive `GpuiForm` and `Koruma` on a struct, create the generated input entities, copy each change into the generated value holder, and call `validate()` on the holder.

Three crates do the work:

- **gpui-form** generates the value holder, the field struct and the input constructors.
- **koruma** runs the validation rules. The rules come from `koruma-collection`.
- **rust-i18n** resolves labels and error messages through `crate::i18n::localize`.

The page needs the `form` Cargo feature, which the default build includes. `cargo run --no-default-features` leaves it out. gpui-form is the `freeoxide-gpui-form` package, pinned to a git revision in `Cargo.toml`.

## Defining a form model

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

`GpuiForm` generates three types:

| Type | Purpose |
|------|---------|
| `RegistrationFormFormFields` | One input entity per field |
| `RegistrationFormFormValueHolder` | The current values, each wrapped in an `Option`, with a `validate()` method that returns the failed rules per field |
| `RegistrationFormFormComponents` | Functions that build each input, such as `name_input(window, cx)` |

`Koruma` adds `validate()` to `RegistrationForm` itself. The page validates the holder, because a half-filled form has missing values. [Tests](/docs/testing/) can validate the plain struct without GPUI.

## Validation rules

| Validator | Module | Accepts | Used on |
|-----------|--------|---------|---------|
| `NonEmptyValidation` | `koruma_collection::collection` | A string with at least one character. Spaces alone pass. | `name`, `password` |
| `EmailValidation` | `koruma_collection::format` | A valid email address, such as `user@example.com` | `email` |
| `PhoneNumberValidation` | `koruma_collection::format` | A number that the `phonenumber` crate parses and reports as valid, such as `+1 415 555 2671` | `phone` |
| `UrlValidation` | `koruma_collection::format` | A URL that `url::Url::parse` accepts, with any scheme | `website` (optional) |

The email, phone and URL validators need the `email`, `phone-number` and `url` features of `koruma-collection`. The root `Cargo.toml` enables them.

Configure a validator with builder setters, for example `RangeValidation::<_>::builder().min(18).max(120)` from `koruma_collection::numeric`. In the value holder, fields typed `String` also get a required check. A cleared input is stored as `None` and fails that check.

## Wiring input state

The generated field names append the component: `name_input`, not `name`. Create the inputs in the page constructor. Subscribe to `InputEvent::Change` to copy each value into the holder. This excerpt shows two of the five fields:

```rust
pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
    let name_input = cx.new(|cx| RegistrationFormFormComponents::name_input(window, cx));
    let password_input =
        cx.new(|cx| RegistrationFormFormComponents::password_input(window, cx));
    password_input.update(cx, |state, cx| state.set_masked(true, window, cx));
    // ... one per field

    let _subscriptions = vec![
        Self::subscribe_field(FormField::Name, &name_input, cx),
        Self::subscribe_field(FormField::Password, &password_input, cx),
        // ... one per field
    ];

    Self {
        current_data: RegistrationFormFormValueHolder::default(),
        fields: RegistrationFormFormFields { name_input, password_input /* ... */ },
        agree_terms: false,
        submitted: false,
        touched: false,
        dirty: false,
        cached_errors: Default::default(),
        _subscriptions,
    }
}

fn subscribe_field(
    field: FormField,
    input: &Entity<InputState>,
    cx: &mut Context<Self>,
) -> Subscription {
    cx.subscribe(input, move |this: &mut FormPage, state: Entity<InputState>, event: &InputEvent, cx| {
        if let InputEvent::Change = event {
            let text = state.read(cx).value();
            let value = if text.is_empty() { None } else { Some(text.to_string()) };
            field.set_on(&mut this.current_data, value);
            this.dirty = true;
            this.submitted = false;
        }
    })
}
```

`FormField` is an enum in `form_page.rs` with one variant per field. The page stores the subscriptions because dropping a `Subscription` cancels it.

## Building the form UI

The layout uses `v_form()` and `field()` from `gpui_kit::component::form`. `FormPage::render_field` builds one row, with a label, a required marker, a description, an error line and the input:

```rust
fn render_field(&self, field_kind: FormField, danger: Hsla) -> Field {
    let error = self.error_for_field(field_kind);
    let description = crate::i18n::localize(field_kind.description_key());

    field()
        .label(crate::i18n::localize(field_kind.label_key()))
        .required(!matches!(field_kind, FormField::Website))
        .description_fn(move |_, _| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().child(description.clone()))
                .when_some(error.clone(), |el, err| {
                    el.child(div().text_color(danger).text_xs().child(err))
                })
        })
        .child(Input::new(self.field_input(field_kind)))
}
```

This version is shortened. The real one also sets an ARIA label on each input, adds a show/hide toggle to the password, sets input content types, and marks the error as an alert. The rows sit inside `v_form().label_width(px(160.))`.

## Localized labels and error messages

`FormField::label_key()` and `FormField::description_key()` return locale keys, which the page passes to `crate::i18n::localize`. The keys are in `locales/en.yml` and `locales/zh-CN.yml`:

```yaml
registration_form:
  name_label: "Full Name"
  email_label: "Email"
  name_description: "Enter your full name."
validation:
  required: "This field is required."
  email: "Enter a valid email address."
```

The page uses the error keys `validation.required`, `validation.non_empty`, `validation.email`, `validation.phone_number` and `validation.url`. An empty Name field shows `validation.required`.

`recompute_validation()` maps each failed validator to a key, one field at a time:

```rust
self.cached_errors[FormField::Name as usize] =
    field_error_keys(&e.name().all(), |v| match v {
        RegistrationFormFormValueHolderNameKorumaValidator::RequiredValidation(_) => {
            "validation.required"
        }
        RegistrationFormFormValueHolderNameKorumaValidator::NonEmptyValidation(_) => {
            "validation.non_empty"
        }
    });
```

`error_for_field()` localizes the keys on every render, so a locale switch updates the messages. Several errors on one field are joined with newlines. See [internationalization](/docs/i18n/) for adding a locale.

## Validation timing

Errors stay hidden until the first submit, which sets `touched`. Each edit sets `dirty`. When both are set, `render` recomputes the errors and clears `dirty`, so errors update as the user types.

## Handling submission

The submit button marks the form touched, recomputes the errors, and checks the terms checkbox:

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
        } else if valid {
            window.push_notification(crate::i18n::localize("form_notification_agree_terms"), cx);
        } else {
            window.push_notification(crate::i18n::localize("form_notification_fix_errors"), cx);
        }
        cx.notify();
    }))
```

1. **Valid, terms accepted:** `submitted` is set, and the page shows a success banner and a notification.
2. **Valid, terms not accepted:** a notification asks the user to accept the terms.
3. **Invalid:** a notification asks the user to fix the errors, which show under their fields.

The example sends no data. Add your request or database write to the first branch. The terms checkbox is a plain `agree_terms` flag, not a koruma field.

Reset clears every input and the holder, unchecks the terms box, and clears `touched`, `submitted`, `dirty` and the cached errors.

## Adding custom validators

Write a custom validator the same way as the built-in ones, then use it in `#[koruma(...)]`. The [form validation tutorial](/blog/form-validation-rust-tutorial/) has a worked example.