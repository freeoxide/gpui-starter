// No `use super::*`: gpui's `test` proc-macro glob would make bare `#[test]`
// recurse infinitely. Import only what we need.
use std::{cell::RefCell, rc::Rc};

use gpui_kit::prelude::*;
use gpui_kit::{AnyView, Context, Entity, TestAppContext, Window, div, px, size};

use super::super::{FloatingUiPage, PaletteId, PaletteSyncState, apply_change, init};
use super::{emit_asset_change, emit_color_change, palette_view_factory};

#[gpui_kit::test]
async fn emit_color_change_pushes_one_palette_event(cx: &mut TestAppContext) {
    cx.update(|cx| {
        emit_color_change("#30A46C".to_string(), cx);
    });
    let events = cx.update(crate::events::drain);
    assert_eq!(events.len(), 1);
    assert!(matches!(
        &events[0].kind,
        crate::events::AppEventKind::PaletteChanged { palette, value }
            if palette == "color" && value == "#30A46C"
    ));
}

#[gpui_kit::test]
async fn emit_asset_change_pushes_one_palette_event(cx: &mut TestAppContext) {
    cx.update(|cx| {
        emit_asset_change("🚀".to_string(), cx);
    });
    let events = cx.update(crate::events::drain);
    assert_eq!(events.len(), 1);
    assert!(matches!(
        &events[0].kind,
        crate::events::AppEventKind::PaletteChanged { palette, value }
            if palette == "assets" && value == "🚀"
    ));
}

struct PaletteHost {
    view: AnyView,
}

impl Render for PaletteHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.view.clone())
    }
}

#[gpui_kit::test]
async fn all_three_views_construct_in_a_window(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for id in PaletteId::ALL {
        let factory = palette_view_factory(*id);
        cx.open_window(size(px(300.), px(300.)), |window, cx| PaletteHost {
            view: factory(window, cx),
        });
    }
}

#[gpui_kit::test]
async fn page_constructs_and_reflects_sync_state(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(init);
    cx.update(|cx| apply_change("color", "#30A46C", cx));
    let page_slot = Rc::new(RefCell::new(None::<Entity<FloatingUiPage>>));
    let window = {
        let page_slot = page_slot.clone();
        cx.open_window(size(px(400.), px(400.)), |window, cx| {
            let page = cx.new(|cx| FloatingUiPage::new(window, cx));
            *page_slot.borrow_mut() = Some(page.clone());
            PaletteHost { view: page.into() }
        })
    };
    let page = page_slot.borrow().clone().unwrap();
    cx.update(|cx| {
        window
            .update(cx, |_, window, app| {
                page.update(app, |page, page_cx| {
                    let _frame = page.render(window, page_cx);
                });
            })
            .unwrap();
    });
    cx.read(|cx| {
        let sync = cx.global::<PaletteSyncState>();
        assert_eq!(sync.color_hex, "#30A46C");
    });
}
