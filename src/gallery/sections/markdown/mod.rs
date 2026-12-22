mod editor;
mod mention;
mod stream;
mod table;

use gpui_kit::{App, Window};

use crate::gallery::registry::GallerySection;

pub fn register(sections: &mut Vec<GallerySection>, window: &mut Window, cx: &mut App) {
    editor::register(sections, window, cx);
    table::register(sections, window, cx);
    stream::register(sections, window, cx);
}
