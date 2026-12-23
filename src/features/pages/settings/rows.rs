use gpui_kit::component::{ActiveTheme as _, label::Label, v_flex};
use gpui_kit::{Context, Div, Role, SharedString, Stateful, div, prelude::*};

use crate::accessibility::A11yExt as _;

use super::SettingsPage;

pub(crate) fn settings_card_base(cx: &Context<SettingsPage>) -> Div {
    v_flex()
        .gap_3()
        .p_4()
        .rounded(cx.theme().radius)
        .border_1()
        .border_color(cx.theme().border)
}

pub(crate) fn section_heading(id: &'static str, title: impl Into<SharedString>) -> Stateful<Div> {
    let title = title.into();
    div()
        .id(id)
        .a11y(Role::Heading, title.clone())
        .aria_level(2)
        .child(Label::new(title))
}

#[cfg(any(
    feature = "auth-core",
    feature = "microphone",
    feature = "notifications"
))]
pub(crate) fn status_row(
    scope: &'static str,
    id: &'static str,
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
) -> impl IntoElement {
    let label = label.into();
    let value = value.into();
    let text = format!("{label}: {value}");
    div()
        .id(gpui_kit::ElementId::Name(SharedString::from(format!(
            "{scope}-{id}"
        ))))
        .a11y(Role::Paragraph, text)
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .child(Label::new(label))
        .child(div().text_sm().child(value))
}
