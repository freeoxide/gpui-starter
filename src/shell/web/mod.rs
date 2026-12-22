mod connectivity;
mod document_meta;
pub mod router;

use gpui_kit::App;

pub fn install(cx: &mut App) {
    crate::platform::web::dispatch::install(cx);
    router::install();
    document_meta::install(cx);
    connectivity::install_listeners();
}
