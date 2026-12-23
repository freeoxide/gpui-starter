---
title: "GPUI routing: pages, sidebar and deep links"
label: Routing
description: "How gpui-starter routes between GPUI pages with Rust enums: the Page and AppRoute types, sidebar, page shortcuts, deep links, and steps to add a page."
---

gpui-starter routes with two enums. `Page` lists the top-level views in the sidebar. `AppRoute` wraps a `Page`, adds sub-routes, and parses deep links. The types are in `src/shell/page.rs` and `src/shell/route.rs`. Navigation state and rendering are in `src/shell/root/app_root/`. There is no router crate.

## The Page enum

`src/shell/page.rs` defines one variant per top-level view:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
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

| Method | Return type | What it does |
|--------|-------------|--------------|
| `title(&self)` | `&'static str` | English label, used in logs and as a fallback |
| `localized_title(&self)` | `String` | Translated label for the sidebar and header |
| `icon(&self)` | `IconName` | Icon rendered next to the sidebar entry |
| `all()` | `&'static [Page]` | Ordered list the sidebar is built from. Module-gated pages are included only when their feature is on |
| `host()` | `&'static str` | Deep link host segment for the page |
| `from_host(host)` | `Option<Page>` | Inverse of `host()` over `Page::all()`. Deep links resolve through it |
| `title_key()` | `&'static str` | Locale key for the localized title |

The enum always has all 25 variants. `Page::all()` returns only the pages compiled in: 9 in the default build, 4 with `--no-default-features`, and 25 with `--all-features`.

## The AppRoute type

`src/shell/route.rs` defines `AppRoute`:

```rust
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppRoute {
    Page(Page),
    SettingsNotifications,
}
```

`SettingsNotifications` maps to `Page::Settings` through `page_for_render()`. The settings page renders, and code can still tell that the notifications subsection is selected.

| Method | Return type | What it does |
|--------|-------------|--------------|
| `page(page)` | `Self` | Constructor for a standard page |
| `page_for_render(&self)` | `Page` | Maps a sub-route to its parent page |
| `title(&self)` | `&'static str` | English header title for the route |
| `localized_title(&self)` | `String` | Translated title for the header and status bar |
| `to_url(&self)` | `String` | Serializes to a `gpui-starter://` URL |
| `parse_deep_link(input)` | `Result<Self, AppError>` | Parses a deep link string into a route |
| `to_hash(&self)` | `String` | Serializes to a URL hash such as `#/settings/notifications`, for the web build |
| `from_hash(hash)` | `Result<Self, AppError>` | Parses a URL hash. An empty hash gives the default route |

The default route is `AppRoute::Page(Page::Home)`, from the `Default` impl.

## Render dispatch

`AppRoot` in `src/shell/root/app_root/state.rs` stores an `active_route: AppRoute` field and a `pages: HashMap<Page, AnyView>`. `AppRoot::new` fills the map by calling `create_page(page, window, cx)` for each entry in `Page::all()`. `unchecked_active_page_view` looks up the page for the active route and falls back to Home:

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

`create_page` in the same file is the per-page constructor match. Arms for module-gated pages carry the matching `cfg`.

`active_page_view` wraps this with an error boundary check. If a render panic was detected since the last frame, it shows a `RenderErrorPage` instead. The user can leave it with the reload button or by navigating to another page. See the [error boundaries guide](/docs/error-boundaries/).

## Changing pages

`set_route` returns early when the route is unchanged. Otherwise it sets `active_route`, clears any error boundary, saves the route to `AppConfig`, moves focus to the content area, and calls `cx.notify()`. On web it also pushes the route into `location.hash`:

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
    let route_url = route.to_url();
    tracing::info!(target: "gpui_starter::root", route = ?route, route_url, "navigating");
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
```

`AppConfig` is saved to `state.json`, so the last viewed page is restored on the next launch.

`set_route` is internal to the crate and needs a window. From a service or command, emit an event instead, as `src/services/commands.rs` does:

```rust
events::emit(AppEventKind::Navigate(AppRoute::page(Page::Settings)), cx);
```

Sidebar items call `set_route` on click:

```rust
on_click: Rc::new(cx.listener(move |this, _: &ClickEvent, window, cx| {
    this.set_route(AppRoute::page(page), window, cx);
})),
```

The item's `active` flag is `!self.render_error && active_page == page`. While the error boundary is showing, no sidebar item is highlighted.

## Keyboard navigation

The first nine entries of `Page::all()` get the shortcuts `secondary-1` through `secondary-9`. Pages after the ninth have no shortcut. `secondary-` is Cmd on macOS and Ctrl on Windows, Linux and wasm (see `src/services/keys.rs`). `AppRoot::new` registers the bindings (shortened here):

```rust
let bindings = Page::all()
    .iter()
    .enumerate()
    .take(9)
    .map(|(i, _)| {
        crate::services::keys::binding(&crate::services::keys::page(i), NavigateToPage(i), None, cx)
    })
    .collect::<Vec<_>>();
cx.bind_keys(bindings);
```

The `NavigateToPage` handler looks up the entry at that index and calls `set_route`. The sidebar context menu has a Refresh entry that dispatches `RefreshPage`. It calls `cx.notify()` and keeps the current route.

Cmd+B (Ctrl+B on Windows and Linux) toggles the sidebar. Cmd+K (Ctrl+K on Windows and Linux) opens the [command launcher](/docs/command-launcher/), which can also navigate to pages.

## Deep link handling

Parsing works in every build. Whether the OS opens `gpui-starter://` links with the app depends on the platform:

- **Windows:** the app registers the scheme at startup when built with the `platform-pack` feature, which is off by default (`src/platform/deep_link_registration.rs`).
- **Linux:** the desktop entry `resources/com.gpui-starter.app.desktop` declares the scheme. It takes effect when that file is installed, not with `cargo run`.
- **macOS:** the release bundle script, `scripts/create-release-app.sh`, does not declare the scheme.

To test without OS registration, pass the link as an argument:

```bash
cargo run -- gpui-starter://settings/notifications
```

When a link arrives:

1. `single_instance::preflight()` returns the first command-line argument that starts with `gpui-starter://`.
2. If another instance is already running, the link is sent to it over a local IPC socket. If that fails, the link is appended to a queue file.
3. The primary instance emits `AppEventKind::DeepLinkReceived(link)` into the global `AppEventQueue`.
4. `AppRoot` observes the queue and passes each link to `handle_deep_link` (shortened here):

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

`handle_deep_link` offers the link to the auth callback handler first, if the `auth-core` feature is on. Otherwise it calls `AppRoute::parse_deep_link`. A parse error is emitted as an app error.

### Deep link validation

`parse_deep_link` validates the URL before it matches a route:

1. **URL parsing** with the `url` crate.
2. **Scheme check** against `APP_URL_SCHEME` (`gpui-starter`).
3. **Host resolution** with `Page::from_host(host)` over the cfg-gated `Page::all()`. Unknown hosts and hosts of disabled features are rejected.
4. **Path segment validation.** A segment is rejected if it contains `..`, equals `.`, or contains `/`, `\`, `<`, `>`, `|` or `"`.
5. **Query parameters are ignored.** Matching uses only the host and path, so query data never reaches dispatch.

### Deep link URL map

A host resolves only if its page is compiled in. The default build accepts the hosts `home`, `form`, `settings`, `notifications`, `diagnostics`, `query-playground`, `error-playground`, `about` and `sign-in`. A minimal build (`--no-default-features`) accepts `home`, `settings`, `error-playground` and `about`. The other hosts need their module's feature or `--all-features`.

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

Unsupported schemes, unknown hosts and unknown paths return `AppError::InvalidDeepLink`.

## Adding a new page

Create the view in `src/features/pages/` and export it from `src/features/pages/mod.rs`. Then register it in the steps below. The examples add a `Profile` page.

To make the page optional, also add a feature to `Cargo.toml` and a module to `modules.toml`. `CONTRIBUTING.md` covers that workflow.

### 1. Add a Page variant

In `src/shell/page.rs`, add the variant:

```rust
pub enum Page {
    Home,
    Form,
    // ...existing variants...
    Profile, // new
}
```

Update `title`, `title_key`, `host`, and `icon`, and add the variant to `all()`. For an optional page, put `#[cfg(feature = "...")]` on its `all()` entry. The enum variant itself is not gated. Add the `nav_*` key to both `locales/en.yml` and `locales/zh-CN.yml`. `tests/qa_localization.rs` fails when the two files do not have the same keys.

### 2. Add an AppRoute mapping (sub-routes only)

Ordinary pages need no change in `src/shell/route.rs`. `to_url` builds `gpui-starter://{page.host()}`, and `parse_deep_link` resolves the host through `Page::from_host`. A sub-route needs a match arm in `parse_deep_link`, next to `SettingsNotifications`:

```rust
// In parse_deep_link match:
(Page::Settings, ["notifications"]) => Ok(Self::SettingsNotifications),
```

### 3. Add a render branch

In `src/shell/root/app_root/state.rs`, import the page and add a `create_page` arm that builds it. For an optional page, put the same `cfg` on both:

```rust
Page::Profile => Some(cx.new(|cx| ProfilePage::new(window, cx)).into()),
```

The compiler flags missing arms in `title`, `title_key`, `host` and `icon`. `create_page` ends with `_ => None`, so a missing render arm compiles. The page is then left out of the page map, and the view falls back to Home.

## Testing routes

`src/shell/route.test.rs` covers valid deep links, unknown hosts, path traversal, and scheme validation. The tests `to_hash_round_trips_every_page` and `every_page_host_parses_as_a_deep_link` loop over `Page::all()`, so a new page is checked automatically. The second one also fails when two pages share a host.

`test_sidebar_pages_exist` in `tests/e2e_navigation.rs` compares `Page::all()` with a hand-written list. Add the new page to that list, or the test fails. Add a test case for the new deep link as well:

```rust
#[test]
fn parse_profile_deep_link() {
    let route = AppRoute::parse_deep_link("gpui-starter://profile").unwrap();
    assert_eq!(route, AppRoute::Page(Page::Profile));
}
```

For more on testing GPUI applications, see the [testing guide](/docs/testing/).
