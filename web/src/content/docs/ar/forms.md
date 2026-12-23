---
title: "التحقق من صحة نماذج GPUI باستخدام gpui-form وkoruma"
label: النماذج
description: "بناء نماذج متحقق من صحتها في تطبيق Rust GPUI باستخدام gpui-form وkoruma: نموذج البيانات، حالة الحقول، توقيت التحقق، الأخطاء المترجمة، ومعالجة الإرسال."
---

يتضمن gpui-starter نموذج تسجيل عاملاً في `src/features/pages/form_page.rs`. لبناء نموذجك الخاص، اشتق `GpuiForm` و`Koruma` على بنية `struct`، وأنشئ كيانات الإدخال المولّدة، وانسخ كل تغيير إلى حامل القيم المولّد، واستدعِ `validate()` على الحامل.

تتولى ثلاث حزم إنجاز العمل:

- **gpui-form** تولّد حامل القيم، وبنية الحقول، ومنشئات حقول الإدخال.
- **koruma** تشغّل قواعد التحقق. وتأتي القواعد من `koruma-collection`.
- **rust-i18n** تترجم التسميات ورسائل الخطأ عبر `crate::i18n::localize`.

تحتاج الصفحة إلى ميزة Cargo المسماة `form`، التي يتضمنها البناء الافتراضي. يستثنيها الأمر `cargo run --no-default-features`. وتمثل gpui-form الحزمة `freeoxide-gpui-form`، المثبّتة على مراجعة git في `Cargo.toml`.

## تعريف نموذج البيانات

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

يولّد `GpuiForm` ثلاثة أنواع:

| النوع | الغرض |
|------|---------|
| `RegistrationFormFormFields` | كيان إدخال واحد لكل حقل |
| `RegistrationFormFormValueHolder` | القيم الحالية، كل منها مغلّفة في `Option`، مع دالة `validate()` تعيد القواعد التي فشل التحقق منها لكل حقل |
| `RegistrationFormFormComponents` | دوال تبني كل حقل إدخال، مثل `name_input(window, cx)` |

يضيف `Koruma` الدالة `validate()` إلى `RegistrationForm` نفسها. تتحقق الصفحة من الحامل لأن النموذج غير المكتمل يحتوي على قيم مفقودة. ويمكن [للاختبارات](/ar/docs/testing/) التحقق من البنية البسيطة مباشرة بدون GPUI.

## قواعد التحقق

| المدقق | الوحدة | يقبل | مستخدم في |
|-----------|--------|---------|---------|
| `NonEmptyValidation` | `koruma_collection::collection` | نصاً يحتوي على حرف واحد على الأقل. المسافات وحدها تُقبل. | `name`, `password` |
| `EmailValidation` | `koruma_collection::format` | عنوان بريد إلكتروني صالحاً، مثل `user@example.com` | `email` |
| `PhoneNumberValidation` | `koruma_collection::format` | رقماً تحلّله الحزمة `phonenumber` وتعتبره صالحاً، مثل `+1 415 555 2671` | `phone` |
| `UrlValidation` | `koruma_collection::format` | رابطاً تقبله `url::Url::parse` بأي بروتوكول | `website` (اختياري) |

تحتاج مدققات البريد الإلكتروني والهاتف والروابط إلى ميزات `email` و`phone-number` و`url` في `koruma-collection`. يفعّلها ملف `Cargo.toml` الجذري.

يمكن ضبط المدقق باستخدام دوال الباني (builder)، مثل `RangeValidation::<_>::builder().min(18).max(120)` من `koruma_collection::numeric`. في حامل القيم، تخضع الحقول من النوع `String` أيضاً للتحقق من أنها مطلوبة. يُخزَّن الحقل المفرَّغ كقيمة `None` ويفشل ذلك التحقق.

## ربط حالة الإدخال

تضيف الأسماء المولّدة للحقول نوع المكون في نهايتها: `name_input` وليس `name`. أنشئ حقول الإدخال في دالة بناء الصفحة. اشترك في `InputEvent::Change` لنسخ كل قيمة إلى الحامل. يعرض هذا المقتطف حقلين من أصل خمسة:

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

`FormField` هو تعداد (`enum`) في `form_page.rs` يحتوي على تنويعة واحدة لكل حقل. تحتفظ الصفحة بالاشتراكات لأن إسقاط `Subscription` يؤدي إلى إلغائه.

## بناء واجهة النموذج

يستخدم التخطيط `v_form()` و`field()` من `gpui_kit::component::form`. تبني `FormPage::render_field` صفاً واحداً يحتوي على التسمية، وعلامة الحقل المطلوب، والوصف، وسطر الخطأ، وحقل الإدخال:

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

هذه النسخة مختصرة. النسخة الفعلية تضبط أيضاً تسمية ARIA على كل حقل إدخال، وتضيف زر إظهار/إخفاء لكلمة المرور، وتضبط أنواع محتوى الإدخال، وتميّز رسالة الخطأ كتنبيه (`alert`). وتوضع الصفوف داخل `v_form().label_width(px(160.))`.

## التسميات ورسائل الخطأ المترجمة

تعيد الدالتان `FormField::label_key()` و`FormField::description_key()` مفاتيح لغوية تمررها الصفحة إلى `crate::i18n::localize`. توجد المفاتيح في `locales/en.yml` و`locales/zh-CN.yml`:

```yaml
registration_form:
  name_label: "Full Name"
  email_label: "Email"
  name_description: "Enter your full name."
validation:
  required: "This field is required."
  email: "Enter a valid email address."
```

تستخدم الصفحة مفاتيح الخطأ `validation.required` و`validation.non_empty` و`validation.email` و`validation.phone_number` و`validation.url`. يعرض حقل الاسم الفارغ الرسالة `validation.required`.

تربط `recompute_validation()` كل مدقق فاشل بمفتاح، حقلاً تلو الآخر:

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

تترجم `error_for_field()` المفاتيح عند كل تصيير، لذا فإن تبديل اللغة يحدّث الرسائل مباشرة. تُدمج عدة أخطاء للحقل الواحد بأسطر جديدة. راجع [التدويل](/ar/docs/i18n/) لإضافة لغة جديدة.

## توقيت التحقق

تبقى الأخطاء مخفية حتى أول محاولة إرسال، مما يضبط `touched`. يضبط كل تعديل `dirty`. وعند ضبط الاثنين معاً، تعيد `render` حساب الأخطاء وتمسح `dirty`، فتتحدث الأخطاء أثناء كتابة المستخدم.

## معالجة الإرسال

يعيّن زر الإرسال النموذج كـ `touched`، ويعيد حساب الأخطاء، ويتحقق من مربع الموافقة على الشروط:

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

1. **صالح وتمت الموافقة على الشروط:** يُضبط `submitted`، وتعرض الصفحة شريط نجاح وإشعاراً.
2. **صالح ولم تتم الموافقة على الشروط:** يطلب إشعار من المستخدم الموافقة على الشروط.
3. **غير صالح:** يطلب إشعار من المستخدم تصحيح الأخطاء التي تظهر أسفل حقولها.

لا يرسل المثال أي بيانات. أضف طلب الشبكة أو الكتابة في قاعدة البيانات في الفرع الأول. مربع الموافقة على الشروط هو علم بسيط `agree_terms` وليس حقل koruma.

يمسح زر إعادة التعيين جميع حقول الإدخال والحامل، ويزيل تحديد مربع الشروط، ويمسح `touched` و`submitted` و`dirty` والأخطاء المخزنة مؤقتاً.

## إضافة مدققات مخصصة

اكتب مدققاً مخصصاً بالطريقة نفسها التي كُتبت بها المدققات المضمّنة، ثم استخدمه في `#[koruma(...)]`. يحتوي [دليل التحقق من صحة النماذج](/blog/form-validation-rust-tutorial/) على مثال عملي.
