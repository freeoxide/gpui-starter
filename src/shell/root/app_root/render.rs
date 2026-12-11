use std::rc::Rc;

use gpui_kit::component::{
    ActiveTheme as _, Collapsible, Icon, IconName, Side, Sizable as _, h_flex,
    menu::PopupMenu,
    resizable::{h_resizable, resizable_panel},
    sidebar::{
        Sidebar, SidebarGroup, SidebarHeader, SidebarItem, SidebarMenuItem, SidebarToggleButton,
    },
    v_flex,
};
use gpui_kit::{prelude::*, *};

use crate::accessibility::A11yExt;
use crate::app::ToggleSearch;
use crate::features::pages::{ReloadCurrentPage, RenderErrorPage, TriggerRenderError};
use crate::page::Page;
use crate::routes::AppRoute;

use super::super::actions::{NavigateToPage, RefreshPage, ToggleSidebar, is_rtl_locale};
use super::super::frame_time;
use super::state::AppRoot;

impl Render for AppRoot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // gpui has no a11y activation callback (it refreshes the window on AT
        // connect/disconnect); deferred so refresh runs at App level.
        if window.is_a11y_active() != crate::accessibility::snapshot(cx).bridge_enabled {
            cx.defer(crate::accessibility::refresh);
        }

        // clock (not std::time): Instant::now panics at runtime on wasm.
        let render_started = crate::platform::clock::Instant::now();
        let page_title: SharedString = if self.render_error {
            crate::i18n::localize("render_error_title")
        } else {
            self.active_route.localized_title()
        }
        .into();
        let active_page = self.active_route.page_for_render();
        let rtl = is_rtl_locale(&crate::app::current_locale(cx));
        let side = if rtl { Side::Right } else { Side::Left };

        // The rail keeps only the toggle when collapsed; the 32px logo plus a
        // button cannot fit the 48px icon rail.
        let sidebar_header = h_flex()
            .w_full()
            .gap_2()
            .items_center()
            .map(|this| {
                if self.collapsed {
                    this.justify_center()
                } else {
                    this.justify_between()
                }
            })
            .when(!self.collapsed, |this| {
                this.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(cx.theme().radius_lg)
                        .bg(cx.theme().primary)
                        .text_color(cx.theme().primary_foreground)
                        .size_8()
                        .flex_shrink_0()
                        .child(Icon::new(IconName::Star)),
                )
            })
            .child(
                SidebarToggleButton::new()
                    .side(side)
                    .collapsed(self.collapsed)
                    // Icon-only control; the label tracks the panel icon swap.
                    .accessibility_label(if self.collapsed {
                        crate::i18n::localize("sidebar_expand")
                    } else {
                        crate::i18n::localize("sidebar_collapse")
                    })
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_sidebar(cx))),
            );

        let sidebar = Sidebar::new("app-sidebar")
            .w(relative(1.))
            .border_0()
            .collapsed(self.collapsed)
            .side(side)
            .header(
                v_flex()
                    .w_full()
                    .gap_4()
                    .child(SidebarHeader::new().w_full().child(sidebar_header)),
            )
            .child(
                SidebarGroup::new(crate::i18n::localize("sidebar_navigation")).children(
                    Page::all().iter().enumerate().map(|(ix, page)| {
                        let page = *page;
                        let context_menu: Rc<
                            dyn Fn(PopupMenu, &mut Window, &mut App) -> PopupMenu,
                        > = Rc::new(move |menu, _window, _cx| {
                            menu.menu_with_icon(
                                crate::i18n::localize("menu_navigate"),
                                Icon::new(IconName::ArrowRight),
                                Box::new(NavigateToPage(page as usize)),
                            )
                            .separator()
                            .menu_with_icon(
                                crate::i18n::localize("menu_refresh"),
                                Icon::new(IconName::Redo2),
                                Box::new(RefreshPage),
                            )
                            .separator()
                            .menu_with_icon(
                                crate::i18n::localize("menu_settings"),
                                Icon::new(IconName::Settings2),
                                Box::new(NavigateToPage(Page::Settings as usize)),
                            )
                        });
                        NavItem {
                            page,
                            active: !self.render_error && active_page == page,
                            collapsed: self.collapsed,
                            // accesskit stores position_in_set 0-based; AT
                            // bridges report the stored value +1.
                            position: ix,
                            total: Page::all().len(),
                            on_click: Rc::new(cx.listener(
                                move |this, _: &ClickEvent, window, cx| {
                                    this.set_route(AppRoute::page(page), window, cx);
                                },
                            )),
                            context_menu,
                        }
                    }),
                ),
            );

        let content_v = v_flex()
            .id("main")
            .role(Role::Main)
            .flex_1()
            .h_full()
            .overflow_x_hidden()
            .child(
                div()
                    .id("header")
                    .p_4()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(
                        div()
                            .id("page-title")
                            .a11y(Role::Heading, page_title.clone())
                            .aria_level(1)
                            // Navigation focus lands on the content area, which
                            // announces nothing; the live region speaks the title.
                            .a11y_live(accesskit::Live::Polite)
                            .text_xl()
                            .font_weight(FontWeight::BOLD)
                            .child(page_title.clone()),
                    ),
            )
            .child(
                div()
                    .id("page")
                    .a11y(Role::Region, page_title)
                    .flex_1()
                    .overflow_y_scroll()
                    .child({
                        let _render_guard = crate::lifecycle::enter_render_path();
                        self.active_page_view(cx)
                    }),
            );

        // Expanded: the resizable panel gives the sidebar's relative width
        // a definite size. Collapsed: a fixed 48px rail sibling, because a
        // ResizablePanel child's keyed size would pin it at the panel width.
        let layout: AnyElement = if self.collapsed {
            let rail = div().id("sidebar-rail").h_full().flex_shrink_0().child(
                div()
                    .id("sidebar-nav")
                    .a11y(
                        Role::Navigation,
                        crate::i18n::localize("sidebar_main_navigation"),
                    )
                    .aria_size_of_set(Page::all().len())
                    .child(sidebar),
            );
            let content = div().flex_1().min_w_0().h_full().child(content_v);
            let mut row = div().id("app-layout").flex().size_full();
            if rtl {
                row = row.child(content).child(rail);
            } else {
                row = row.child(rail).child(content);
            }
            row.into_any_element()
        } else {
            let sidebar_panel = resizable_panel()
                .size(px(255.))
                .size_range(px(180.)..px(400.))
                // The sidebar keeps the width the user dragged it to; window
                // resizes are absorbed by the content panel.
                .fixed()
                .child(
                    div()
                        .id("sidebar-nav")
                        .h_full()
                        .w_full()
                        .a11y(
                            Role::Navigation,
                            crate::i18n::localize("sidebar_main_navigation"),
                        )
                        // AT-SPI derives each item's setsize from the nearest
                        // ancestor that declares one; item-level values are ignored.
                        .aria_size_of_set(Page::all().len())
                        .child(sidebar),
                );
            let mut layout = h_resizable("app-layout");
            let content_panel = resizable_panel().child(content_v);
            if rtl {
                layout = layout.child(content_panel).child(sidebar_panel);
            } else {
                layout = layout.child(sidebar_panel).child(content_panel);
            }
            layout.into_any_element()
        };

        let content_area = div()
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|_, _: &ToggleSearch, _, cx| {
                crate::features::command_palette::open_launcher(cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, cx| {
                this.toggle_sidebar(cx);
            }))
            .on_action(cx.listener(|this, action: &NavigateToPage, window, cx| {
                let pages = Page::all();
                if let Some(&page) = pages.get(action.0) {
                    this.set_route(AppRoute::page(page), window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &RefreshPage, _, cx| {
                let current = this.active_route.page_for_render();
                // Force a re-render by calling notify, since set_route
                // no-ops when the route is unchanged.
                cx.notify();
                tracing::info!(target: "gpui_starter::root", page = ?current, "page refreshed");
            }))
            .on_action(cx.listener(|this, _: &ReloadCurrentPage, _, cx| {
                tracing::info!(
                    target: "gpui_starter::root",
                    "reloading page after render error"
                );
                this.render_error = false;
                this.error_page = None;
                cx.notify();
            }))
            // Test the boundary UI without a real render panic (fatal in GPUI).
            .on_action(cx.listener(|this, action: &TriggerRenderError, _, cx| {
                tracing::info!(
                    target: "gpui_starter::root",
                    message = %action.message,
                    "error boundary activated via TriggerRenderError action"
                );
                this.render_error = true;
                this.error_page = Some(cx.new(|_| RenderErrorPage::new(action.message.clone())));
                cx.notify();
            }))
            .flex_1()
            .overflow_hidden()
            .child(layout);

        let elapsed_us = render_started.elapsed().as_micros() as u64;

        frame_time::store_frame_time(elapsed_us);

        if frame_time::is_slow_frame(elapsed_us) {
            tracing::warn!(
                target: "gpui_starter::root::render",
                route = %self.active_route.title(),
                elapsed_us,
                threshold_us = frame_time::SLOW_FRAME_THRESHOLD_US,
                "slow frame detected"
            );
        }

        let root_column = v_flex()
            .size_full()
            .child(self.title_bar.clone())
            .child(content_area);
        let root_column = root_column.child(crate::status_bar::render(&self.active_route, cx));
        #[cfg(feature = "floating-ui")]
        let root_column = root_column.child(self.floating_host.clone());
        #[cfg(feature = "floating-ui")]
        let root_column = root_column.child(self.floating_ui_host.clone());
        #[cfg(feature = "tutorial")]
        {
            crate::features::tutorial::target(
                "tour-viewport",
                root_column.child(self.tutorial.clone()),
            )
            .into_any_element()
        }
        #[cfg(not(feature = "tutorial"))]
        {
            root_column.into_any_element()
        }
    }
}

/// Wrapper over [`SidebarMenuItem`] layering set-position metadata and
/// direct AT activation; the item's own node reports label and selection.
#[derive(Clone)]
struct NavItem {
    page: Page,
    active: bool,
    collapsed: bool,
    position: usize,
    total: usize,
    on_click: Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>,
    context_menu: Rc<dyn Fn(PopupMenu, &mut Window, &mut App) -> PopupMenu>,
}

impl Collapsible for NavItem {
    fn is_collapsed(&self) -> bool {
        self.collapsed
    }

    fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }
}

impl SidebarItem for NavItem {
    fn render(
        self,
        id: impl Into<ElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let id = id.into();
        let label = self.page.localized_title();
        let item_on_click = self.on_click.clone();
        let activate = self.on_click;
        let context_menu = self.context_menu.clone();
        let item = SidebarMenuItem::new(label.clone())
            .icon(Icon::new(self.page.icon()).small())
            .active(self.active)
            .collapsed(self.collapsed)
            .on_click(move |ev, window, cx| item_on_click(ev, window, cx))
            .context_menu(move |menu, window, cx| context_menu(menu, window, cx));

        let row = div()
            .id(id.clone())
            .a11y(Role::ListItem, label)
            .aria_selected(self.active)
            .aria_position_in_set(self.position)
            .aria_size_of_set(self.total)
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                activate(&ClickEvent::default(), window, cx);
            })
            .child(item.render(id, window, cx));

        if matches!(self.page, Page::Gallery) {
            #[cfg(feature = "tutorial")]
            {
                crate::features::tutorial::target("sidebar-gallery", row).into_any_element()
            }
            #[cfg(not(feature = "tutorial"))]
            {
                row.into_any_element()
            }
        } else {
            row.into_any_element()
        }
    }
}
