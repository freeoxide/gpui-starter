---
title: "Routing and navigation"
description: "Multi-page navigation with Rust enums, sidebar, deep link parsing, and keyboard shortcuts in gpui-starter"
---

Routing in gpui-starter is built around two enums: `Page` defines what appears in the sidebar, and `AppRoute` adds sub-routes and deep link support. The whole system lives in `src/shell/page.rs` and `src/shell/route.rs`. No router crate, no string matching, just exhaustive pattern matching the compiler can check.

If you are new to the project, start with the [getting started guide](/docs/getting-started/) to get the app running first. The [architecture overview](/docs/architecture/) covers how routing fits into the broader app structure.

## The Page enum

The sidebar is driven by `Page` in `src/shell/page.rs`. Each variant corresponds to a top-level view:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Page {
    Home,
    Form,
    Settings,
    Notifications,
    Diagnostics,
    QueryPlayground,
    QueryDevToolsV2,
    ErrorPlayground,
    About,
    SystemControls,
    Gallery,
    CanvasShowcase,
    InfiniteCanvas,
    MultiuserCanvas,
    FloatingUi,
    ImageEditor,
    Microphone,
    Audio,
    Analytics,
    Music,
    SignIn,
    DesktopWidgets,
    Wgpu,
    ShaderCanvas,
    ModelViewer,
}
```

`Page` provides the methods you will use everywhere:

| Method | Return type | What it does |
|--------|-------------|--------------|
| `title(&self)` | `&'static str` | Human-readable label for sidebar and header |
| `icon(&self)` | `IconName` | Icon rendered next to the sidebar entry |
| `all()` | `&'static [Page]` | Ordered list used to build the sidebar menu (cfg-gated per module) |
| `host()` | `&'static str` | Deep-link host segment; single source of truth for the Page/host mapping |
| `from_host(host)` | `Option<Page>` | Inverse of `host()` over `Page::all()`; deep links resolve through it |
| `title_key()` | `&'static str` | Locale key for the localized title |

The sidebar iterates `Page::all()` to build its menu. Add a variant, update `title`/`title_key`/`host`/`icon`, add it to `all()` (behind the module cfg when module-gated), and the sidebar picks it up automatically. No separate route config file to maintain.

## The AppRoute type

`src/shell/route.rs` defines `AppRoute`, a two-level routing type. It wraps `Page` for standard navigation and adds sub-routes for specific destinations within a page:

```rust
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppRoute {
    Page(Page),
    SettingsNotifications,
}
```

`SettingsNotifications` maps to `Page::Settings` through `page_for_render()`. That means the settings page renders, but your code can tell it is showing the notifications subsection specifically.

| Method | Return type | What it does |
|--------|-------------|--------------|
| `page(page)` | `Self` | Constructor for standard pages |
| `page_for_render(&self)` | `Page` | Collapses sub-routes to their parent page |
| `title(&self)` | `&'static str` | Header title for the current route |
| `to_url(&self)` | `String` | Serializes to a deep link URL |
| `parse_deep_link(input)` | `Result<Self, AppError>` | Parses a deep link string into a route |

The default route is `AppRoute::Page(Page::Home)` via the `Default` impl.

## Render dispatch

`AppRoot` in `src/shell/root/app_root/state.rs` stores an `active_route: AppRoute` field and a `pages: HashMap<Page, AnyView>` built at construction by iterating `Page::all()` and calling `create_page(page, window, cx)` for each page. `unchecked_active_page_view` looks the resolved page up in that map (falling back to Home):

```rust
fn unchecked_active_page_view(&self) -> AnyView {
    let page = self.active_route.page_for_render();
    self.pages
        .get(&page)
        .or_else(|| self.pages.get(&Page::Home))
        .cloned()
        .expect("home page is always in the page map")
}
```

`create_page` in the same file is the per-page constructor match, with cfg-gated arms for module-gated pages.

There is also an `active_page_view` method that wraps this with an error boundary check. If a render panic was detected since the last frame, it swaps in a `RenderErrorPage` fallback instead. The user can dismiss it with "Reload Page" or by navigating away. Read more about this pattern in the [architecture doc](/docs/architecture/).

## Changing pages

`set_route` updates `active_route`, persists the new route to the config file, clears any active error boundary, and calls `cx.notify()` to trigger a re-render:

```rust
fn set_route(&mut self, route: AppRoute, window: &mut Window, cx: &mut Context<Self>) {
    if self.active_route == route {
        return; // no-op if already on this route
    }
    let route_url = route.to_url();
    tracing::info!(route = ?route, route_url, "navigating");
    self.active_route = route.clone();
    self.render_error = false;
    self.error_page = None;
    crate::app_state::update_config(cx, |config| {
        config.active_route = route;
    });
    cx.notify();
}
```

Because the active route is stored in `AppConfig`, the last viewed page is restored on the next launch. The config system is covered in the [architecture overview](/docs/architecture/).

Sidebar items call `set_route` on click:

```rust
SidebarMenuItem::new(page.title())
    .icon(Icon::new(page.icon()).small())
    .active(!self.render_error && active_page == page)
    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
        this.set_route(AppRoute::page(page), window, cx);
    }))
```

Note the `!self.render_error &&` guard on the `active` state. When the error boundary is showing, no sidebar item highlights, which signals to the user that something went wrong on the current page.

## Keyboard navigation

gpui-starter binds the first nine pages in `Page::all()` to `secondary-1` through `secondary-9` — Cmd on macOS, Ctrl on Windows/Linux/wasm (`src/app/keys.rs::page`). This happens during `AppRoot::new`:

```rust
let bindings = Page::all()
    .iter()
    .enumerate()
    .take(9)
    .map(|(i, _)| {
        crate::app::keys::binding(&crate::app::keys::page(i), NavigateToPage(i), None, cx)
    })
    .collect::<Vec<_>>();
cx.bind_keys(bindings);
```

The `NavigateToPage` action handler looks up the page at that index and calls `set_route`. There is also a `RefreshPage` action bound to the context menu on each sidebar item, which forces a re-render via `cx.notify()` without changing the route.

The [command launcher](/docs/command-launcher/) provides another way to navigate: open it with `Cmd+K` and type a page name.

## Deep link handling

The app registers the `gpui-starter://` URL scheme with the OS. When macOS opens a URL with this scheme, here is the flow:

1. `single_instance::preflight()` inspects CLI args for any argument starting with `gpui-starter://`.
2. If the app is already running, the deep link is forwarded to the primary instance via IPC (local socket) or a queue file fallback.
3. The primary instance emits `AppEventKind::DeepLinkReceived(link)` into the global `AppEventQueue`.
4. `AppRoot` observes the event queue and calls `AppRoute::parse_deep_link` on the URL:

```rust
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
            // ...
        }
    }
})
.detach();
```

`handle_deep_link` first offers the link to the auth callback handler (behind the `auth-core` feature), then parses it:

### Deep link validation

`parse_deep_link` does not just pattern-match. It runs a validation pipeline before route matching:

1. **URL parsing** via the `url` crate. Malformed input returns `AppError::InvalidDeepLink`.
2. **Scheme check** against the `APP_URL_SCHEME` constant (`gpui-starter`).
3. **Host resolution** via `Page::from_host(host)` over the cfg-gated `Page::all()`. Unknown or feature-disabled hosts are rejected.
4. **Path segment validation** that blocks traversal sequences (any segment containing `..`, or equal to `.`) and forbidden characters (`/`, `\`, `<`, `>`, `|`, `"`).
5. **Query parameters ignored** — matching consumes host and path only, so query data never reaches dispatch.

This matters because deep links come from outside the app. A malicious URL in a web page or email should not be able to inject control characters or path traversal sequences into your routing logic.

### Deep link URL map

After validation, the host and path segments map to routes:

| URL | Route |
|-----|-------|
| `gpui-starter://home` | `Page(Home)` |
| `gpui-starter://form` | `Page(Form)` |
| `gpui-starter://settings` | `Page(Settings)` |
| `gpui-starter://settings/notifications` | `SettingsNotifications` |
| `gpui-starter://notifications` | `Page(Notifications)` |
| `gpui-starter://diagnostics` | `Page(Diagnostics)` |
| `gpui-starter://query-playground` | `Page(QueryPlayground)` |
| `gpui-starter://query-devtools-v2` | `Page(QueryDevToolsV2)` |
| `gpui-starter://error-playground` | `Page(ErrorPlayground)` |
| `gpui-starter://about` | `Page(About)` |
| `gpui-starter://system-controls` | `Page(SystemControls)` |
| `gpui-starter://gallery` | `Page(Gallery)` |
| `gpui-starter://canvas-showcase` | `Page(CanvasShowcase)` |
| `gpui-starter://infinite-canvas` | `Page(InfiniteCanvas)` |
| `gpui-starter://multiuser-canvas` | `Page(MultiuserCanvas)` |
| `gpui-starter://floating-ui` | `Page(FloatingUi)` |
| `gpui-starter://image-editor` | `Page(ImageEditor)` |
| `gpui-starter://microphone` | `Page(Microphone)` |
| `gpui-starter://audio` | `Page(Audio)` |
| `gpui-starter://analytics` | `Page(Analytics)` |
| `gpui-starter://music` | `Page(Music)` |
| `gpui-starter://sign-in` | `Page(SignIn)` |
| `gpui-starter://desktop-widgets` | `Page(DesktopWidgets)` |
| `gpui-starter://wgpu` | `Page(Wgpu)` |
| `gpui-starter://shader-canvas` | `Page(ShaderCanvas)` |
| `gpui-starter://model-viewer` | `Page(ModelViewer)` |

URLs with an unsupported scheme or unknown host return `AppError::InvalidDeepLink`.

## Adding a new page

Adding a route requires changes in three files.

### 1. Add a Page variant

In `src/shell/page.rs`, add the variant and update the methods:

```rust
pub enum Page {
    Home,
    Form,
    // ...existing variants...
    Profile, // new
}
```

Update `title`, `title_key`, `host`, and `icon`, and add the variant to `all()` — behind `#[cfg(feature = "...")]` when the page is module-gated. The sidebar menu rebuilds from `Page::all()`, so the new entry appears automatically when its feature is on.

### 2. Add an AppRoute mapping

In `src/shell/route.rs`, no per-page mapping is needed for ordinary pages: `to_url` formats `gpui-starter://{page.host()}` and `parse_deep_link` resolves the host through `Page::from_host`, which searches the cfg-gated `Page::all()`. Adding the variant and its `host()` arm is sufficient for deep links. Only sub-routes need a match arm, alongside `SettingsNotifications`:

```rust
// In parse_deep_link match:
(Page::Settings, ["notifications"]) => Ok(Self::SettingsNotifications),
```

### 3. Add a render branch

In `src/shell/root/app_root/state.rs`, add a `create_page` match arm constructing the page (cfg-gated like its neighbors). `AppRoot::new` builds the `pages` map by iterating `Page::all()` and calling `create_page`, so no new field is needed:

```rust
#[cfg(feature = "profile")]
Page::Profile => Some(cx.new(|cx| ProfilePage::new(window, cx)).into()),
```

That is it. The compiler will tell you if you missed anything because the `match` statements are exhaustive.

## Testing routes

The route module has a companion test file at `src/shell/route.test.rs`. It covers valid deep links, unknown hosts, path traversal attempts, and scheme validation. When you add a new route, add a test case for its deep link URL:

```rust
#[test]
fn parse_profile_deep_link() {
    let route = AppRoute::parse_deep_link("gpui-starter://profile").unwrap();
    assert_eq!(route, AppRoute::Page(Page::Profile));
}
```

For more on testing GPUI applications, see the [testing guide](/docs/testing/).
