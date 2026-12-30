use gpui_kit::component::{Size, button::DropdownButton};
use gpui_kit::*;
use serde::Deserialize;

use crate::gallery::demo::{self, SizeToggle};

pub(crate) use crate::gallery::demo::{demo_toolbar, section};

actions!(gallery_overlays, [ProbeAction]);

#[derive(Action, Clone, PartialEq, Eq, Deserialize)]
#[action(namespace = gallery_overlays, no_json)]
pub(crate) enum DemoToggle {
    XSmall,
    Small,
    Medium,
    Large,
}

impl SizeToggle for DemoToggle {
    const SIZES: [(Size, Self); 4] = [
        (Size::XSmall, Self::XSmall),
        (Size::Small, Self::Small),
        (Size::Medium, Self::Medium),
        (Size::Large, Self::Large),
    ];
}

pub(crate) fn size_dropdown(id: &'static str, size: Size) -> DropdownButton {
    demo::size_dropdown::<DemoToggle>(id, size)
}
