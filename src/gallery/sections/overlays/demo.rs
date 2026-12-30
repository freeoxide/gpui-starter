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

impl DemoToggle {
    pub(crate) fn size(&self) -> Option<Size> {
        match self {
            DemoToggle::XSmall => Some(Size::XSmall),
            DemoToggle::Small => Some(Size::Small),
            DemoToggle::Medium => Some(Size::Medium),
            DemoToggle::Large => Some(Size::Large),
        }
    }
}

impl SizeToggle for DemoToggle {
    fn xsmall() -> Self {
        Self::XSmall
    }
    fn small() -> Self {
        Self::Small
    }
    fn medium() -> Self {
        Self::Medium
    }
    fn large() -> Self {
        Self::Large
    }
}

pub(crate) fn size_dropdown(id: &'static str, size: Size) -> DropdownButton {
    demo::size_dropdown::<DemoToggle>(id, size)
}
