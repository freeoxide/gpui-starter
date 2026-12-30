use gpui_kit::{prelude::*, *};

#[cfg(feature = "analytics")]
use crate::features::pages::AnalyticsPage;
#[cfg(feature = "audio")]
use crate::features::pages::AudioPage;
#[cfg(feature = "canvas-showcase")]
use crate::features::pages::CanvasShowcasePage;
#[cfg(feature = "desktop-widgets")]
use crate::features::pages::DesktopWidgetsPage;
#[cfg(feature = "diagnostics")]
use crate::features::pages::DiagnosticsPage;
#[cfg(feature = "floating-ui")]
use crate::features::pages::FloatingUiPage;
#[cfg(feature = "form")]
use crate::features::pages::FormPage;
#[cfg(feature = "image-editor")]
use crate::features::pages::ImageEditorPage;
#[cfg(feature = "infinite-canvas")]
use crate::features::pages::InfiniteCanvasPage;
#[cfg(feature = "microphone")]
use crate::features::pages::MicrophonePage;
#[cfg(feature = "model-viewer")]
use crate::features::pages::ModelViewerPage;
#[cfg(feature = "collab-canvas")]
use crate::features::pages::MultiuserCanvasPage;
#[cfg(feature = "music")]
use crate::features::pages::MusicPage;
#[cfg(feature = "notifications")]
use crate::features::pages::NotificationsPage;
#[cfg(feature = "query-devtools")]
use crate::features::pages::QueryDevToolsV2Page;
#[cfg(feature = "query")]
use crate::features::pages::QueryPlaygroundPage;
#[cfg(feature = "shader-canvas")]
use crate::features::pages::ShaderCanvasPage;
#[cfg(feature = "sign-in")]
use crate::features::pages::SignInPage;
#[cfg(feature = "system-controls")]
use crate::features::pages::SystemControlsPage;
use crate::features::pages::{
    AboutPage, ErrorPlaygroundPage, HomePage, RenderErrorPage, SettingsPage,
};
#[cfg(feature = "wgpu")]
use crate::features::wgpu::WgpuPage;
#[cfg(feature = "gallery")]
use crate::gallery::GalleryPage;
use crate::page::Page;
use crate::title_bar::AppTitleBar;
use crate::{
    events::{self, AppEventKind},
    routes::AppRoute,
};

use super::super::actions::ToggleSidebar;
use crate::routes::NavigateToPage;

pub struct AppRoot {
    pub(crate) focus_handle: FocusHandle,
    pub(crate) title_bar: Entity<AppTitleBar>,
    pub(crate) active_route: AppRoute,
    pub(crate) collapsed: bool,
    last_active_tasks: usize,
    pub(crate) pages: std::collections::HashMap<Page, AnyView>,
    #[cfg(feature = "floating-ui")]
    pub(crate) floating_host: Entity<crate::ui::floating::OverlayFloatHost>,
    #[cfg(feature = "tutorial")]
    pub(crate) tutorial: Entity<crate::features::tutorial::TourController>,

    pub(crate) render_error: bool,
    pub(crate) error_page: Option<Entity<RenderErrorPage>>,
}

impl AppRoot {
    pub fn new(
        title: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let title_bar = cx.new(|cx| AppTitleBar::new(title, cx));
        #[cfg(feature = "floating-ui")]
        let floating_host = cx.new(|cx| crate::ui::floating::OverlayFloatHost::new(window, cx));
        let (active_route, collapsed) =
            crate::app_state::with_config(cx, |c| (c.active_route.clone(), c.sidebar_collapsed));
        let mut pages = std::collections::HashMap::new();
        for &page in Page::all() {
            if is_created_on_first_visit(page) && page != active_route.page_for_render() {
                continue;
            }
            if let Some(view) = create_page(page, window, cx) {
                pages.insert(page, view);
            }
        }
        #[cfg(feature = "tutorial")]
        let tutorial = cx.new(|cx| crate::features::tutorial::TourController::new(window, cx));
        #[cfg(feature = "tutorial")]
        cx.set_global(crate::features::tutorial::TourHandle(tutorial.clone()));

        #[cfg(feature = "gpui-query")]
        if !cx.has_global::<gpui_query::client::QueryClient>() {
            cx.set_global(gpui_query::client::QueryClient::new());
        }

        cx.observe_global::<events::AppEventQueue>(|_, cx| {
            for event in events::drain(cx) {
                match event.kind {
                    AppEventKind::Navigate(route) => {
                        defer_to_root_window(cx, move |this, window, cx| {
                            this.set_route(route, window, cx)
                        });
                    }
                    AppEventKind::DeepLinkReceived(link) => {
                        defer_to_root_window(cx, move |this, window, cx| {
                            handle_deep_link(this, &link, window, cx)
                        });
                    }
                    AppEventKind::AppError { message, severity } => {
                        tracing::warn!(target: "gpui_starter::root", error = %message, ?severity, "app error event received");
                        crate::error_surface::report(
                            message,
                            severity,
                            crate::error_surface::ErrorCategory::System,
                            vec![crate::error_surface::ErrorAction::Dismiss],
                            cx,
                        );
                        cx.notify();
                    }
                    AppEventKind::DiagnosticsChanged => {}
                    #[cfg(feature = "floating-ui")]
                    AppEventKind::PaletteChanged { palette, value } => {
                        crate::features::pages::floating_ui::apply_change(&palette, &value, cx);
                    }
                    #[cfg(not(feature = "floating-ui"))]
                    AppEventKind::PaletteChanged { .. } => {}
                    AppEventKind::Test { message } => {
                        tracing::info!(target: "gpui_starter::root", message, "test event received");
                    }
                    AppEventKind::RemoteCommand(cmd) => {
                        use crate::platform::ipc::command::ForwardedCommand;
                        match cmd {
                            ForwardedCommand::TogglePalette => {
                                crate::features::command_palette::open_launcher(cx);
                            }
                            ForwardedCommand::DeepLink(link) => {
                                defer_to_root_window(cx, move |this, window, cx| {
                                    handle_deep_link(this, &link, window, cx)
                                });
                            }
                            ForwardedCommand::ShowWindow => {
                                if let Some(root) = crate::runtime::root_window::root_window(cx)
                                    && let Err(err) =
                                        root.update(cx, |_, window, _| window.activate_window())
                                {
                                    tracing::warn!(
                                        target: "gpui_starter::root",
                                        error = %err,
                                        "failed to raise the root window"
                                    );
                                }
                            }
                            ForwardedCommand::HideWindow
                            | ForwardedCommand::Quit
                            | ForwardedCommand::ReloadConfig => {
                                tracing::debug!(
                                    target: "gpui_starter::root",
                                    cmd = %cmd.label(),
                                    "remote command forwarded (no-op at boilerplate level)"
                                );
                            }
                        }
                    }
                }
            }
        })
        .detach();
        cx.observe_global::<crate::tasks::TaskRegistry>(|this, cx| {
            let active = crate::tasks::active_count(cx);
            if this.last_active_tasks == active {
                return;
            }
            this.last_active_tasks = active;
            tracing::debug!(
                target: "gpui_starter::root::render",
                active_tasks = active,
                "TaskRegistry active count changed; notifying root"
            );
            cx.notify();
        })
        .detach();
        #[cfg(feature = "notifications")]
        notify_on::<crate::notifications::NativeNotificationState>(cx).detach();
        #[cfg(feature = "notifications")]
        notify_on::<crate::notifications::inbox::NotificationInboxState>(cx).detach();
        notify_on::<crate::connectivity::ConnectivitySnapshot>(cx).detach();
        #[cfg(feature = "auth-core")]
        notify_on::<crate::session::SessionSnapshot>(cx).detach();
        #[cfg(feature = "updater")]
        notify_on::<crate::updater::UpdateSnapshot>(cx).detach();
        notify_on::<crate::error_surface::ErrorSurfaceState>(cx).detach();
        cx.observe_window_bounds(window, |_, window, cx| {
            let persisted =
                super::persisted_bounds(&window.window_bounds(), super::display_uuid(window, cx));
            crate::app_state::update_config(cx, |config| {
                config.window_bounds = Some(persisted);
            });
        })
        .detach();
        // why: gpui clears focus when the focused element leaves the tree, leaving the keyboard dead.
        cx.on_focus_lost(window, |this, window, cx| {
            window
                .focus_lost_restore_target(cx)
                .unwrap_or_else(|| this.focus_handle.clone())
                .focus(window, cx);
        })
        .detach();

        let last_active_tasks = crate::tasks::active_count(cx);

        let all_pages = Page::all();
        let bindings = all_pages
            .iter()
            .enumerate()
            .take(9)
            .map(|(i, _)| {
                crate::services::keys::binding(
                    &crate::services::keys::page(i),
                    NavigateToPage(i),
                    None,
                    cx,
                )
            })
            .chain(std::iter::once(crate::services::keys::binding(
                crate::services::keys::TOGGLE_SIDEBAR,
                ToggleSidebar,
                None,
                cx,
            )))
            .collect::<Vec<_>>();
        cx.bind_keys(bindings);

        Self {
            focus_handle: cx.focus_handle(),
            title_bar,
            active_route,
            collapsed,
            last_active_tasks,
            pages,
            #[cfg(feature = "floating-ui")]
            floating_host,
            #[cfg(feature = "tutorial")]
            tutorial,
            render_error: false,
            error_page: None,
        }
    }

    pub(crate) fn active_page_view(&mut self, cx: &mut Context<Self>) -> AnyView {
        if crate::lifecycle::take_render_panic() {
            tracing::warn!(
                target: "gpui_starter::root",
                "render panic detected – activating error boundary"
            );
            self.render_error = true;
            let summary = crate::lifecycle::last_panic_summary()
                .unwrap_or_else(|| crate::i18n::localize("render_error_unknown"));
            self.error_page = Some(cx.new(|_| RenderErrorPage::new(summary)));
        }

        if self.render_error
            && let Some(error_page) = &self.error_page
        {
            return error_page.clone().into();
        }

        self.unchecked_active_page_view()
    }

    pub(crate) fn unchecked_active_page_view(&self) -> AnyView {
        let page = self.active_route.page_for_render();
        self.pages
            .get(&page)
            .or_else(|| self.pages.get(&Page::Home))
            .cloned()
            .expect("home page is always in the page map")
    }

    pub(crate) fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.collapsed = !self.collapsed;
        crate::app_state::update_config(cx, |config| {
            config.sidebar_collapsed = self.collapsed;
        });
        cx.notify();
    }

    pub(crate) fn set_route(
        &mut self,
        route: AppRoute,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.active_route == route {
            return;
        }
        let route_url = route.to_url();
        tracing::info!(target: "gpui_starter::root", route = ?route, route_url, "navigating");
        let page = route.page_for_render();
        if !self.pages.contains_key(&page)
            && let Some(view) = create_page(page, window, cx)
        {
            self.pages.insert(page, view);
        }
        self.active_route = route.clone();
        self.render_error = false;
        self.error_page = None;
        #[cfg(target_family = "wasm")]
        crate::shell::web::router::push_route_hash(&route);
        crate::app_state::update_config(cx, |config| {
            config.active_route = route;
        });
        self.focus_handle.focus(window, cx);
        cx.notify();
    }
}

fn is_created_on_first_visit(page: Page) -> bool {
    matches!(page, Page::Gallery | Page::InfiniteCanvas)
}

#[allow(unreachable_patterns)]
pub(super) fn create_page(
    page: Page,
    window: &mut Window,
    cx: &mut Context<AppRoot>,
) -> Option<AnyView> {
    match page {
        Page::Home => Some(cx.new(|_| HomePage::new()).into()),
        #[cfg(feature = "form")]
        Page::Form => Some(cx.new(|cx| FormPage::new(window, cx)).into()),
        Page::Settings => Some(cx.new(|cx| SettingsPage::new(window, cx)).into()),
        #[cfg(feature = "notifications")]
        Page::Notifications => Some(cx.new(|cx| NotificationsPage::new(window, cx)).into()),
        #[cfg(feature = "diagnostics")]
        Page::Diagnostics => Some(cx.new(|cx| DiagnosticsPage::new(window, cx)).into()),
        #[cfg(feature = "query")]
        Page::QueryPlayground => Some(cx.new(|cx| QueryPlaygroundPage::new(window, cx)).into()),
        #[cfg(feature = "query-devtools")]
        Page::QueryDevToolsV2 => Some(cx.new(|cx| QueryDevToolsV2Page::new(window, cx)).into()),
        Page::ErrorPlayground => Some(cx.new(|_| ErrorPlaygroundPage::new()).into()),
        Page::About => Some(cx.new(|_| AboutPage::new()).into()),
        #[cfg(feature = "system-controls")]
        Page::SystemControls => Some(cx.new(|cx| SystemControlsPage::new(window, cx)).into()),
        #[cfg(feature = "gallery")]
        Page::Gallery => Some(cx.new(|cx| GalleryPage::new(window, cx)).into()),
        #[cfg(feature = "canvas-showcase")]
        Page::CanvasShowcase => Some(cx.new(CanvasShowcasePage::new).into()),
        #[cfg(feature = "infinite-canvas")]
        Page::InfiniteCanvas => Some(cx.new(|cx| InfiniteCanvasPage::new(window, cx)).into()),
        #[cfg(feature = "collab-canvas")]
        Page::MultiuserCanvas => Some(cx.new(|cx| MultiuserCanvasPage::new(window, cx)).into()),
        #[cfg(feature = "floating-ui")]
        Page::FloatingUi => Some(cx.new(|cx| FloatingUiPage::new(window, cx)).into()),
        #[cfg(feature = "image-editor")]
        Page::ImageEditor => Some(cx.new(|cx| ImageEditorPage::new(window, cx)).into()),
        #[cfg(feature = "microphone")]
        Page::Microphone => Some(cx.new(|cx| MicrophonePage::new(window, cx)).into()),
        #[cfg(feature = "audio")]
        Page::Audio => Some(cx.new(|cx| AudioPage::new(window, cx)).into()),
        #[cfg(feature = "analytics")]
        Page::Analytics => Some(cx.new(|cx| AnalyticsPage::new(window, cx)).into()),
        #[cfg(feature = "music")]
        Page::Music => Some(cx.new(|cx| MusicPage::new(window, cx)).into()),
        #[cfg(feature = "sign-in")]
        Page::SignIn => Some(cx.new(|cx| SignInPage::new(window, cx)).into()),
        #[cfg(feature = "desktop-widgets")]
        Page::DesktopWidgets => Some(cx.new(|cx| DesktopWidgetsPage::new(window, cx)).into()),
        #[cfg(feature = "wgpu")]
        Page::Wgpu => Some(cx.new(|cx| WgpuPage::new(window, cx)).into()),
        #[cfg(feature = "shader-canvas")]
        Page::ShaderCanvas => Some(cx.new(|cx| ShaderCanvasPage::new(window, cx)).into()),
        #[cfg(feature = "model-viewer")]
        Page::ModelViewer => Some(cx.new(|cx| ModelViewerPage::new(window, cx)).into()),
        _ => None,
    }
}

fn handle_deep_link(
    this: &mut AppRoot,
    link: &str,
    window: &mut Window,
    cx: &mut Context<AppRoot>,
) {
    #[cfg(feature = "auth-core")]
    if crate::services::auth::handle_callback_link(link, cx) {
        return;
    }
    match AppRoute::parse_deep_link(link) {
        Ok(route) => this.set_route(route, window, cx),
        Err(err) => events::emit_error(err, cx),
    }
}

// why: event observers run inside the AppRoot entity lease with no window in scope.
fn defer_to_root_window<F>(cx: &mut Context<AppRoot>, f: F)
where
    F: FnOnce(&mut AppRoot, &mut Window, &mut Context<AppRoot>) + 'static,
{
    let Some(handle) =
        crate::runtime::root_window::root_window(cx).and_then(|h| h.downcast::<AppRoot>())
    else {
        return;
    };
    cx.defer(move |cx| {
        if let Err(err) = handle.update(cx, f) {
            tracing::warn!(
                target: "gpui_starter::root",
                error = %err,
                "root window unavailable for deferred navigation"
            );
        }
    });
}

fn notify_on<T: Global>(cx: &mut Context<AppRoot>) -> Subscription {
    cx.observe_global::<T>(|_, cx| {
        cx.notify();
    })
}
