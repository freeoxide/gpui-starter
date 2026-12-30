use gpui_kit::{Entity, EntityId, TestAppContext, VisualTestContext, px, size};

use crate::app_state::{AppConfig, install_for_tests};
use crate::page::Page;
use crate::routes::AppRoute;

use super::state::AppRoot;

pub(super) fn install_app_globals(config: AppConfig, cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install_for_tests(config, cx);
        crate::capabilities::initialize(cx);
        #[cfg(feature = "gpui-form")]
        gpui_form::i18n::init(cx);
        crate::services::locale::set_locale("en", cx);
        cx.set_global(crate::events::AppEventQueue::default());
        crate::tasks::initialize(cx);
        crate::error_surface::initialize(cx);
        #[cfg(feature = "notifications")]
        crate::notifications::initialize(cx);
        #[cfg(feature = "microphone")]
        crate::microphone::initialize(cx);
        cx.set_global(crate::services::tokio_runtime::TokioRuntimeGlobal(
            crate::services::tokio_runtime::TokioRuntime::new(),
        ));
        #[cfg(feature = "floating-ui")]
        crate::ui::floating::init(cx);
        #[cfg(feature = "floating-ui")]
        crate::features::pages::floating_ui::init(cx);
    });
}

pub(super) fn open_root(cx: &mut TestAppContext) -> (Entity<AppRoot>, VisualTestContext) {
    let handle = cx.open_window(size(px(1400.), px(900.)), |window, cx| {
        AppRoot::new("test", window, cx)
    });
    let root = handle.root(cx).expect("root view");
    (root, VisualTestContext::from_window(handle.into(), cx))
}

fn view_id(root: &Entity<AppRoot>, page: Page, cx: &VisualTestContext) -> Option<EntityId> {
    cx.read(|cx| root.read(cx).pages.get(&page).map(|view| view.entity_id()))
}

fn visit(root: &Entity<AppRoot>, page: Page, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        root.update(cx, |root, cx| {
            root.set_route(AppRoute::page(page), window, cx)
        })
    });
}

#[gpui_kit::test]
fn the_heavy_pages_are_created_on_the_first_visit_and_kept(cx: &mut TestAppContext) {
    install_app_globals(AppConfig::default(), cx);
    let (root, mut cx) = open_root(cx);

    for &page in Page::all() {
        let is_heavy = matches!(page, Page::Gallery | Page::InfiniteCanvas);
        assert_eq!(view_id(&root, page, &cx).is_none(), is_heavy, "{page:?}");
    }

    let built = Page::all().iter().copied();
    for page in built.filter(|page| matches!(page, Page::Gallery | Page::InfiniteCanvas)) {
        visit(&root, page, &mut cx);
        let first = view_id(&root, page, &cx);
        assert!(first.is_some(), "{page:?}");
        visit(&root, Page::Home, &mut cx);
        visit(&root, page, &mut cx);
        assert_eq!(view_id(&root, page, &cx), first, "{page:?} keeps its state");
    }
}

#[cfg(feature = "gallery")]
#[gpui_kit::test]
fn a_restored_heavy_route_has_its_page_at_startup(cx: &mut TestAppContext) {
    let config = AppConfig {
        active_route: AppRoute::page(Page::Gallery),
        ..AppConfig::default()
    };
    install_app_globals(config, cx);
    let (root, cx) = open_root(cx);

    assert!(view_id(&root, Page::Gallery, &cx).is_some());
    assert!(view_id(&root, Page::InfiniteCanvas, &cx).is_none());
}
