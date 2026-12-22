use wasm_bindgen::{JsCast as _, JsValue, prelude::Closure};

const LOG: &str = "gpui_starter::web::connectivity";

pub fn install_listeners() {
    let Some(window) = web_sys::window() else {
        tracing::warn!(target: LOG, "no window; connectivity listeners not installed");
        return;
    };
    let target: &web_sys::EventTarget = window.as_ref();
    for event in ["online", "offline"] {
        let handler: Closure<dyn FnMut(JsValue)> = Closure::new(|_event: JsValue| {
            crate::platform::web::dispatch::dispatch(crate::connectivity::check_now);
        });
        let registered = target
            .add_event_listener_with_callback(event, handler.as_ref().unchecked_ref())
            .is_ok();
        if registered {
            handler.forget();
        } else {
            tracing::warn!(target: LOG, event, "could not install connectivity listener");
        }
    }
}
