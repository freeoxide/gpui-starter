use gpui_kit::component::{Size, button::DropdownButton};
use gpui_kit::*;
use serde::Deserialize;

use crate::gallery::demo::{self, SizeToggle};

pub(crate) use crate::gallery::demo::{demo_toolbar, section};

#[derive(Action, Clone, PartialEq, Eq, Deserialize)]
#[action(namespace = gallery_tabs, no_json)]
pub(crate) enum DemoToggle {
    SizeXSmall,
    SizeSmall,
    SizeMedium,
    SizeLarge,
    TabsMaxWidthUnlimited,
    TabsMaxWidth60,
    TabsMaxWidth90,
    TabsMaxWidth120,
    TabsMaxWidth160,
    TabsMoreMenu,
    ScrollbarDatasetStandard,
    ScrollbarDatasetWide,
    ScrollbarDatasetStress,
    ScrollbarDatasetShort,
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
