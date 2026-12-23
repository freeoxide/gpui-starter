---
title: "使用 gpui-form 与 koruma 实现 GPUI 表单校验"
label: 表单
description: "在 Rust GPUI 应用中使用 gpui-form 和 koruma 构建带校验的表单：表单模型、输入状态、校验时机、本地化错误与提交处理。"
---

gpui-starter 在 `src/features/pages/form_page.rs` 中包含一个可运行的注册表单。要构建自己的表单，在结构体上派生 `GpuiForm` 和 `Koruma`，创建生成的输入实体，将每次变更复制到生成的值持有者中，并对持有者调用 `validate()`。

主要由三个 crate 协作完成：

- **gpui-form** 生成值持有者、字段结构体和输入框构造函数。
- **koruma** 执行校验规则。规则来自 `koruma-collection`。
- **rust-i18n** 通过 `crate::i18n::localize` 解析标签和错误消息。

该页面依赖 `form` Cargo feature（默认构建已包含）。`cargo run --no-default-features` 会排除它。gpui-form 对应的包名是 `freeoxide-gpui-form`，在 `Cargo.toml` 中固定到指定的 git revision。

## 定义表单模型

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

`GpuiForm` 会生成三个类型：

| 类型 | 用途 |
|------|---------|
| `RegistrationFormFormFields` | 每个字段对应的一个输入实体 |
| `RegistrationFormFormValueHolder` | 当前各字段的值（均包装在 `Option` 中），并提供返回每个字段失败规则的 `validate()` 方法 |
| `RegistrationFormFormComponents` | 构建每个输入框的函数，例如 `name_input(window, cx)` |

`Koruma` 会为 `RegistrationForm` 本身添加 `validate()` 方法。页面校验的是值持有者，因为未填完的表单存在缺失值。[测试](/zh/docs/testing/)可以直接在不启动 GPUI 的情况下校验普通结构体。

## 校验规则

| 校验器 | 模块 | 接受范围 | 使用字段 |
|-----------|--------|---------|---------|
| `NonEmptyValidation` | `koruma_collection::collection` | 至少包含一个字符的字符串。纯空格也会通过。 | `name`, `password` |
| `EmailValidation` | `koruma_collection::format` | 有效的电子邮箱地址，例如 `user@example.com` | `email` |
| `PhoneNumberValidation` | `koruma_collection::format` | 可被 `phonenumber` crate 解析并判定为有效的号码，例如 `+1 415 555 2671` | `phone` |
| `UrlValidation` | `koruma_collection::format` | 可被 `url::Url::parse` 接受的 URL（任意协议） | `website`（可选） |

邮箱、电话和 URL 校验器需要开启 `koruma-collection` 的 `email`、`phone-number` 和 `url` feature，根 `Cargo.toml` 已启用它们。

可以通过构建器方法配置校验器，例如 `koruma_collection::numeric` 中的 `RangeValidation::<_>::builder().min(18).max(120)`。在值持有者中，`String` 类型的字段还会自动附加必填校验。被清空的输入框会存为 `None`，并触发必填校验失败。

## 绑定输入状态

生成的字段名会在末尾附加组件名：`name_input`，而不是 `name`。在页面构造函数中创建输入框，并订阅 `InputEvent::Change` 将每次变化复制到值持有者中。下面片段展示了五个字段中的两个：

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

`FormField` 是 `form_page.rs` 中的枚举，每个字段对应一个变体。页面必须持有这些订阅对象，因为丢弃 `Subscription` 会取消订阅。

## 构建表单 UI

布局使用 `gpui_kit::component::form` 中的 `v_form()` 和 `field()`。`FormPage::render_field` 构建单行，包含标签、必填标记、说明、错误提示行和输入框：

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

这里展示的是简化版本。实际实现还为每个输入框设置了 ARIA 标签，为密码框添加了显示/隐藏切换按钮，设置了输入内容类型，并将错误信息标记为 alert。各行包裹在 `v_form().label_width(px(160.))` 中。

## 本地化标签与错误消息

`FormField::label_key()` 和 `FormField::description_key()` 返回语言键，页面将其传给 `crate::i18n::localize`。这些键定义在 `locales/en.yml` 和 `locales/zh-CN.yml` 中：

```yaml
registration_form:
  name_label: "Full Name"
  email_label: "Email"
  name_description: "Enter your full name."
validation:
  required: "This field is required."
  email: "Enter a valid email address."
```

页面使用的错误键包括 `validation.required`、`validation.non_empty`、`validation.email`、`validation.phone_number` 和 `validation.url`。空的 Name 字段会显示 `validation.required`。

`recompute_validation()` 按字段逐个将失败的校验器映射到对应的键：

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

`error_for_field()` 在每次渲染时对键进行本地化，因此切换语言会立即更新消息。同一字段的多个错误会以换行符拼接。添加新语言请参阅[国际化](/zh/docs/i18n/)。

## 校验时机

错误信息在首次提交前保持隐藏；首次提交会设置 `touched`。每次编辑会设置 `dirty`。当两者同时为真时，`render` 会重新计算错误并清除 `dirty`，从而在用户输入时实时更新错误提示。

## 处理提交

提交按钮会将表单标记为 `touched`、重新计算错误，并检查条款复选框：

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

1. **校验通过且已同意条款：** 设置 `submitted`，页面显示成功横幅和通知。
2. **校验通过但未同意条款：** 通知提示用户勾选同意条款。
3. **校验失败：** 通知提示用户修复字段下方显示的错误。

示例本身不会发送任何数据，你可以在第一个分支中加入网络请求或数据库写入。条款复选框只是一个普通的 `agree_terms` 布尔标志，不属于 koruma 校验字段。

重置操作会清空所有输入框和值持有者、取消勾选条款复选框，并重置 `touched`、`submitted`、`dirty` 以及缓存的错误。

## 添加自定义校验器

编写自定义校验器的方式与内置校验器一致，然后在 `#[koruma(...)]` 中使用即可。[表单校验教程](/blog/form-validation-rust-tutorial/)提供了一个完整示例。
