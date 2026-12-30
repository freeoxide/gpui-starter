use nsh_core::{AccessibilityRole, AccessibilityState, Checked, JsonValue, prelude::*};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

pub const NATIVE_BUTTON: &str = "gpui-starter/native-button";
pub const NATIVE_CHECKBOX: &str = "gpui-starter/native-checkbox";
pub const NATIVE_SEGMENTED: &str = "gpui-starter/native-segmented";
pub const NATIVE_TEXT_FIELD: &str = "gpui-starter/native-text-field";

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn str_val(value: Option<&JsonValue>) -> String {
    value
        .and_then(JsonValue::as_str)
        .unwrap_or_default()
        .to_owned()
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn bool_val(value: Option<&JsonValue>) -> bool {
    value.and_then(JsonValue::as_bool).unwrap_or(false)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct NativeButtonProps {
    pub title: Prop<SharedString>,
    #[prop(default)]
    pub primary: Prop<bool>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    pub label: Prop<Option<SharedString>>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum NativeButtonEvent {
    Press,
}

#[component]
pub fn NativeButton(props: NativeButtonProps, cx: Scope<NativeButtonEvent>) -> impl IntoElement {
    native(NATIVE_BUTTON)
        .prop("title", move || {
            JsonValue::from(props.title.get().to_string())
        })
        .prop("primary", move || JsonValue::from(props.primary.get()))
        .prop("disabled", move || JsonValue::from(props.disabled.get()))
        .on_native_event(move |event: &NativeEvent| {
            if &*event.name == "press" && !props.disabled.get() {
                cx.emit(NativeButtonEvent::Press);
            }
        })
        .role(AccessibilityRole::Button)
        .optional_label(move || {
            props
                .label
                .get()
                .or_else(|| Some(props.title.get()).filter(|title| !title.is_empty()))
        })
        .accessibility_state(move || AccessibilityState {
            disabled: props.disabled.get(),
            ..AccessibilityState::default()
        })
        .focusable(move || !props.disabled.get())
        .self_start()
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct NativeCheckboxProps {
    pub title: Prop<SharedString>,
    #[prop(default)]
    pub checked: Prop<bool>,
    #[prop(default)]
    pub disabled: Prop<bool>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum NativeCheckboxEvent {
    #[args(checked)]
    Change(bool),
}

#[component]
pub fn NativeCheckbox(
    props: NativeCheckboxProps,
    cx: Scope<NativeCheckboxEvent>,
) -> impl IntoElement {
    native(NATIVE_CHECKBOX)
        .prop("title", move || {
            JsonValue::from(props.title.get().to_string())
        })
        .prop("checked", move || JsonValue::from(props.checked.get()))
        .prop("disabled", move || JsonValue::from(props.disabled.get()))
        .on_native_event(move |event: &NativeEvent| {
            if &*event.name == "change"
                && !props.disabled.get()
                && let Some(checked) = event.data["checked"].as_bool()
            {
                cx.emit(NativeCheckboxEvent::Change(checked));
            }
        })
        .role(AccessibilityRole::Checkbox)
        .label(move || props.title.get())
        .accessibility_state(move || AccessibilityState {
            checked: Some(if props.checked.get() {
                Checked::True
            } else {
                Checked::False
            }),
            disabled: props.disabled.get(),
            ..AccessibilityState::default()
        })
        .focusable(move || !props.disabled.get())
        .self_start()
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct NativeSegmentedProps {
    pub items: Prop<Vec<SharedString>>,
    #[prop(default)]
    pub selected: Prop<i32>,
    #[prop(default)]
    pub disabled: Prop<bool>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum NativeSegmentedEvent {
    #[args(index)]
    Change(i32),
}

#[component]
pub fn NativeSegmented(
    props: NativeSegmentedProps,
    cx: Scope<NativeSegmentedEvent>,
) -> impl IntoElement {
    native(NATIVE_SEGMENTED)
        .prop("items", move || {
            JsonValue::Array(
                props
                    .items
                    .get()
                    .into_iter()
                    .map(|item| JsonValue::from(item.to_string()))
                    .collect(),
            )
        })
        .prop("selected", move || JsonValue::from(props.selected.get()))
        .prop("disabled", move || JsonValue::from(props.disabled.get()))
        .on_native_event(move |event: &NativeEvent| {
            if &*event.name == "change"
                && !props.disabled.get()
                && let Some(index) = event.data["index"].as_i64()
            {
                cx.emit(NativeSegmentedEvent::Change(index as i32));
            }
        })
        .role(AccessibilityRole::Radiogroup)
        .focusable(move || !props.disabled.get())
        .w_full()
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct NativeTextFieldProps {
    pub value: Prop<SharedString>,
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    pub label: Prop<Option<SharedString>>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum NativeTextFieldEvent {
    #[args(text)]
    Change(SharedString),
    Blur,
}

#[component]
pub fn NativeTextField(
    props: NativeTextFieldProps,
    cx: Scope<NativeTextFieldEvent>,
) -> impl IntoElement {
    native(NATIVE_TEXT_FIELD)
        .prop("text", move || {
            JsonValue::from(props.value.get().to_string())
        })
        .prop("placeholder", move || {
            JsonValue::from(props.placeholder.get().to_string())
        })
        .prop("disabled", move || JsonValue::from(props.disabled.get()))
        .on_native_event(move |event: &NativeEvent| match &*event.name {
            "change" => {
                if let Some(text) = event.data["text"].as_str() {
                    cx.emit(NativeTextFieldEvent::Change(text.to_owned().into()));
                }
            }
            "blur" => cx.emit(NativeTextFieldEvent::Blur),
            _ => {}
        })
        .role(AccessibilityRole::Textbox)
        .optional_label(props.label)
        .accessibility_state(move || AccessibilityState {
            disabled: props.disabled.get(),
            ..AccessibilityState::default()
        })
        .focusable(move || !props.disabled.get())
        .w_full()
}

#[cfg(target_os = "macos")]
pub fn register_components(components: &nsh_platform_macos::Components) {
    macos::register(components);
}

#[cfg(target_os = "linux")]
pub fn register_components(components: &nsh_platform_linux::Components) {
    linux::register(components);
}

#[cfg(target_os = "windows")]
pub fn register_components(components: &nsh_platform_windows::Components) {
    windows::register(components);
}
