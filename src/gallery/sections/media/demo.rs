use std::sync::Arc;

use gpui_kit::*;

pub(crate) use crate::gallery::demo::{section, size_label};

pub(crate) fn preview_source() -> ImageSource {
    ImageSource::Image(Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        include_bytes!("assets/sdk-preview.svg").to_vec(),
    )))
}
