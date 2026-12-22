---
title: "Sidebar navigation in GPUI: a Rust tutorial"
description: "Build multi-page sidebar navigation in GPUI with a Page enum, a resizable panel, keyboard shortcuts, deep links and a saved route, using gpui-starter code."
date: 2026-05-07
updated: 2026-12-22
tags: [GPUI, Rust, navigation, tutorial]
draft: false
---

GPUI has no built-in router. For a desktop app with a sidebar, model pages as a Rust enum, keep the active page in the root view, and send every navigation through one method. This tutorial shows how [gpui-starter](https://github.com/freeoxide/gpui-starter) does it, including resizing, shortcuts, deep links and restoring the last page.

The excerpts are trimmed from these files:

| File | Contents |
|---|---|
| `src/shell/page.rs` | `Page` enum |
| `src/shell/route.rs` | `AppRoute`, deep link parser, `NavigateToPage` action |
| `src/shell/root/app_root/state.rs` | `AppRoot`, page creation, `set_route` |
| `src/shell/root/app_root/render.rs` | Sidebar and layout |

## Define pages as an enum

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Page {
    Home,
    Form,
    Settings,
    // ...
}

impl Page {
    pub const fn host(self) -> &'static str {
        match self {
            Page::Home => "home",
            Page::Form => "form",
            Page::Settings => "settings",
            // ...
        }
    }

    pub fn all() -> &'static [Page] {
        &[
            Page::Home,
            #[cfg(feature = "form")]
            Page::Form,
            Page::Settings,
            // ...
        ]
    }
}
```

Similar methods return the title, the locale key and the icon. If you add a variant, the compiler reports every one of these matches that lacks it. It does not check `all()`, so a page missing from that list compiles but never appears in the sidebar.

`all()` also applies Cargo features. The default build has nine pages.

## Store the active route

`AppRoute` wraps `Page` so that a route can point to part of a page:

```rust
pub enum AppRoute {
    Page(Page),
    SettingsNotifications,
}
```

`AppRoot` is the main window's view. It holds `active_route: AppRoute` and a `HashMap<Page, AnyView>`. The map is filled at startup by calling `create_page` for each entry in `Page::all()`. Because the views stay alive, a page keeps its entity state, such as form input, while another page is showing.

The content area looks up the active view:

```rust
pub(crate) fn unchecked_active_page_view(&self) -> AnyView {
    let page = self.active_route.page_for_render();
    self.pages
        .get(&page)
        .or_else(|| self.pages.get(&Page::Home))
        .cloned()
        .expect("home page is always in the page map")
}
```

## Send every navigation through one method

```rust
pub(crate) fn set_route(
    &mut self,
    route: AppRoute,
    window: &mut Window,
    cx: &mut Context<Self>,
) {
    if self.active_route == route {
        return;
    }
    self.active_route = route.clone();
    self.render_error = false;
    self.error_page = None;
    crate::app_state::update_config(cx, |config| {
        config.active_route = route;
    });
    self.focus_handle.focus(window, cx);
    cx.notify();
}
```

It clears any [error page](/docs/error-boundaries/), saves the route, moves keyboard focus and asks for a redraw. Sidebar clicks, shortcuts, palette commands and deep links all end here.

## Render the sidebar

The components come from `gpui_kit::component::sidebar`. This is a simplified version of the starter's sidebar, which adds accessibility roles, a header and a context menu:

```rust
let sidebar = Sidebar::new("app-sidebar")
    .w(relative(1.))
    .collapsed(self.collapsed)
    .child(
        SidebarGroup::new("Navigation").children(Page::all().iter().map(|&page| {
            SidebarMenuItem::new(page.localized_title())
                .icon(Icon::new(page.icon()).small())
                .active(active_page == page)
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.set_route(AppRoute::page(page), window, cx);
                }))
        })),
    );
```

## Make it resizable and collapsible

`h_resizable` creates a horizontal split with a draggable divider:

```rust
let sidebar_panel = resizable_panel()
    .size(px(255.))
    .size_range(px(180.)..px(400.))
    .fixed()
    .child(sidebar);
let content_panel = resizable_panel().child(content);

h_resizable("app-layout")
    .child(sidebar_panel)
    .child(content_panel)
```

The collapsed sidebar is not a narrow panel. `AppRoot` switches to a plain flex row, because the resizable panel would hold the collapsed rail at its saved width. `Cmd+B` on macOS, or `Ctrl+B` on Linux and Windows, toggles it, and the state is saved as `sidebar_collapsed`.

For right-to-left locales, the starter swaps the two panels. The check is `is_rtl_locale` in `src/shell/root/actions.rs`. The bundled locales, English and Simplified Chinese, do not use it.

## Add keyboard shortcuts

The first nine pages get `Cmd+1` to `Cmd+9` on macOS and `Ctrl+1` to `Ctrl+9` elsewhere. GPUI's `secondary-` modifier covers both:

```rust
let bindings = Page::all()
    .iter()
    .enumerate()
    .take(9)
    .map(|(i, _)| {
        crate::services::keys::binding(
            &crate::services::keys::page(i), // "secondary-1", "secondary-2", ...
            NavigateToPage(i),
            None,
            cx,
        )
    })
    .collect::<Vec<_>>();
cx.bind_keys(bindings);
```

The root element handles the action:

```rust
.on_action(cx.listener(|this, action: &NavigateToPage, window, cx| {
    if let Some(&page) = Page::all().get(action.0) {
        this.set_route(AppRoute::page(page), window, cx);
    }
}))
```

The number is a position in `Page::all()`, not the enum discriminant. The two differ as soon as a Cargo feature removes a page.

## Open pages from deep links

`AppRoute::parse_deep_link` turns a URL such as `gpui-starter://settings/notifications` into a route. After checking the scheme, host and path segments, it ends with:

```rust
match (page, segments.as_slice()) {
    (Page::Settings, ["notifications"]) => Ok(Self::SettingsNotifications),
    (page, []) => Ok(Self::Page(page)),
    _ => Err(AppError::invalid_deep_link(input, "unknown route")),
}
```

Any program can open a link, so the parser rejects unknown hosts, path traversal and forbidden characters. The OS must also know about the scheme. The starter registers it at startup on Windows when built with `platform-pack`. See [deep link handling](/docs/routing/#deep-link-handling) for the current platform limits.

The parser needs no window, so its tests are plain unit tests:

```rust
#[test]
fn parses_settings_notifications() {
    assert_eq!(
        AppRoute::parse_deep_link("gpui-starter://settings/notifications").unwrap(),
        AppRoute::SettingsNotifications,
    );
}
```

## Restore the last page

`set_route` writes the route to `AppConfig`, which is saved after a 300 ms debounce. `AppRoot::new` reads it back:

```rust
let (active_route, collapsed) =
    crate::app_state::with_config(cx, |c| (c.active_route.clone(), c.sidebar_collapsed));
```

## Limits of this design

There is no back button. Add a history stack in `set_route` if you need one. Creating every page at startup also costs time and memory, so an app with heavy pages may prefer to create them on first visit.

To add a page of your own, follow [Adding a new page](/docs/routing/#adding-a-new-page).
