pub mod command_palette;
#[cfg(feature = "menubar-charts")]
pub mod menubar_charts;
#[cfg(feature = "notch")]
pub mod notch;
pub mod pages;
mod palette;
#[cfg(feature = "tutorial")]
pub mod tutorial;
#[cfg(feature = "wgpu")]
pub mod wgpu;

use gpui_kit::{AnyElement, IntoElement};

pub(crate) fn tour_target(_key: &'static str, child: impl IntoElement) -> AnyElement {
    #[cfg(feature = "tutorial")]
    {
        crate::features::tutorial::target(_key, child).into_any_element()
    }
    #[cfg(not(feature = "tutorial"))]
    {
        child.into_any_element()
    }
}
