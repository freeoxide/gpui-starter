use gpui_kit::component::{
    Size,
    button::{Button, DropdownButton},
};
use gpui_kit::*;
use serde::Deserialize;

use crate::gallery::demo::{self, SizeToggle};

pub(crate) use crate::gallery::demo::{demo_toolbar, section};

#[derive(Action, Clone, PartialEq, Eq, Deserialize)]
#[action(namespace = gallery_inputs, no_json)]
pub(crate) enum DemoToggle {
    SizeXSmall,
    SizeSmall,
    SizeMedium,
    SizeLarge,
    OtpMasked,
    StepperDisabled,
}

impl SizeToggle for DemoToggle {
    const SIZES: [(Size, Self); 4] = [
        (Size::XSmall, Self::SizeXSmall),
        (Size::Small, Self::SizeSmall),
        (Size::Medium, Self::SizeMedium),
        (Size::Large, Self::SizeLarge),
    ];
}

pub(crate) fn size_dropdown(id: &'static str, size: Size) -> DropdownButton {
    demo::size_dropdown::<DemoToggle>(id, size)
}

pub(crate) fn options_dropdown(
    id: &'static str,
    items: Vec<(&'static str, bool, DemoToggle)>,
) -> DropdownButton {
    DropdownButton::new(id)
        .button(Button::new(format!("{id}-trigger")).label("Options"))
        .dropdown_menu(move |menu, _, _| {
            items.iter().fold(menu, |menu, (label, checked, action)| {
                menu.menu_with_check(*label, *checked, Box::new(action.clone()))
            })
        })
}
