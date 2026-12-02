//! WebView punt section: the upstream webview example embeds a native Wry
//! web view through the gpui-webview crate, which this app does not depend on.

use gpui_kit::component::IconName;
use gpui_kit::*;

use crate::gallery::demo::punt_page;
use crate::gallery::registry::GallerySection;

const WEBVIEW_SHAPE: &str = "```rust
let webview = cx.new(|cx| {
    let builder = wry::WebViewBuilder::new();
    WebView::build(builder, window, cx)
});

webview.update(cx, |view, _| view.load_url(&url));
```";

pub struct WebViewSection;

impl WebViewSection {
    pub fn view(_window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self)
    }
}

impl Render for WebViewSection {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        punt_page(
            "webview-why-none",
            "Why there is no web view here",
            "The upstream example embeds a native Wry web view through gpui-webview, \
             which this app does not depend on.",
            IconName::Globe,
            "On gpui-pre, this app's backend, the native view attaches to the window \
             directly, so it covers GPUI content in its bounds, including popovers, \
             dialogs and menus.",
            "It cannot be clipped either: a partly scrolled-out view keeps its full \
             bounds and extends past its container.",
            "webview-shape",
            WEBVIEW_SHAPE,
            &[
                "WebKitGTK embeds only into X11 windows, so a Wayland session needs \
                 XWayland, and WebView::build returns an error on a Wayland window.",
                "GPUI overlays above the page need the gpui-fast backend, on macOS and \
                 Linux; on Windows the page still covers overlays.",
                "For document content, the TextView HTML mode renders markup in place \
                 (see the HTML Render section). For an external page, open_url hands the \
                 link to the default browser.",
            ],
            cx,
        )
    }
}

pub fn register(sections: &mut Vec<GallerySection>, window: &mut Window, cx: &mut App) {
    sections.push(GallerySection::new(
        "webview",
        "WebView",
        "Embedding a native web view needs crates this app does not depend on.",
        WebViewSection::view(window, cx),
    ));
}
