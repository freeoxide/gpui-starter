use gpui_kit::component::{Size, button::DropdownButton};
use gpui_kit::*;
use serde::Deserialize;

use crate::gallery::demo::{self, SizeToggle};

pub(crate) use crate::gallery::demo::{demo_toolbar, section};

#[derive(Action, Clone, PartialEq, Eq, Deserialize)]
#[action(namespace = gallery_forms, no_json)]
pub(crate) enum FormToggle {
    SizeXSmall,
    SizeSmall,
    SizeMedium,
    SizeLarge,
    Horizontal,
    MultipleColumns,
}

impl SizeToggle for FormToggle {
    const SIZES: [(Size, Self); 4] = [
        (Size::XSmall, Self::SizeXSmall),
        (Size::Small, Self::SizeSmall),
        (Size::Medium, Self::SizeMedium),
        (Size::Large, Self::SizeLarge),
    ];
}

pub(crate) fn size_dropdown(id: &'static str, size: Size) -> DropdownButton {
    demo::size_dropdown::<FormToggle>(id, size)
}
