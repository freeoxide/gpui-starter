use std::sync::Arc;

use gpui_kit::*;

pub(crate) use crate::gallery::demo::section;

pub(crate) fn cover_source() -> ImageSource {
    ImageSource::Image(Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        include_bytes!("assets/cover-preview.svg").to_vec(),
    )))
}
