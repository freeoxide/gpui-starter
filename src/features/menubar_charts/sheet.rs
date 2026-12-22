use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, ParentElement, px};

pub fn open_sheet(cx: &mut App) -> bool {
    let Some(handle) = crate::runtime::root_window::root_window(cx) else {
        tracing::warn!(target: super::LOG, "no root window recorded; charts sheet ignored");
        return false;
    };
    handle
        .update(cx, |_, window, cx| {
            if window.has_active_sheet(cx) {
                return true;
            }
            // why: gpui-component re-runs open_sheet's builder on layer rebuilds, so capture one panel.
            let panel = super::panel::ChartsPanel::view(window, cx);
            window.open_sheet(cx, move |sheet, _, _| {
                sheet
                    .size(px(420.))
                    .overlay(true)
                    .overlay_closable(true)
                    .title(crate::i18n::localize("menubar_charts_title"))
                    .child(panel.clone())
            });
            true
        })
        .unwrap_or(false)
}
