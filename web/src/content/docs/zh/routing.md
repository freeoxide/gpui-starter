---
title: "GPUI 路由：页面、侧边栏与深度链接"
label: 路由
description: "gpui-starter 如何使用 Rust 枚举在 GPUI 页面之间路由：Page 和 AppRoute 类型、侧边栏、页面快捷键、深度链接以及添加新页面的步骤。"
---

gpui-starter 使用两个枚举实现路由。`Page` 列出侧边栏中的顶级视图。`AppRoute` 包装 `Page`、添加子路由并解析深度链接。类型定义位于 `src/shell/page.rs` 和 `src/shell/route.rs`。导航状态和渲染位于 `src/shell/root/app_root/`。项目没有引入路由器 crate。

## Page 枚举

`src/shell/page.rs` 为每个顶级视图定义一个变体：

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

| 方法 | 返回类型 | 作用 |
|------|----------|------|
| `title(&self)` | `&'static str` | 英文标签，用于日志和回退显示 |
| `localized_title(&self)` | `String` | 侧边栏和标题栏使用的本地化标签 |
| `icon(&self)` | `IconName` | 渲染在侧边栏条目旁的图标 |
| `all()` | `&'static [Page]` | 用于构建侧边栏的有序列表。模块门控页面仅在对应 feature 开启时包含 |
| `host()` | `&'static str` | 页面对应的深度链接 host 片段 |
| `from_host(host)` | `Option<Page>` | 在 `Page::all()` 上执行 `host()` 的反向查找。深度链接通过它解析 |
| `title_key()` | `&'static str` | 本地化标题的语言包键名 |

该枚举始终包含全部 25 个变体。`Page::all()` 仅返回已编译进来的页面：默认构建为 9 个，`--no-default-features` 为 4 个，`--all-features` 为 25 个。

## AppRoute 类型

`src/shell/route.rs` 定义了 `AppRoute`：

```rust
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppRoute {
    Page(Page),
    SettingsNotifications,
}
```

`SettingsNotifications` 通过 `page_for_render()` 映射到 `Page::Settings`。此时会渲染设置页面，代码仍能区分当前选中的是通知子节。

| 方法 | 返回类型 | 作用 |
|------|----------|------|
| `page(page)` | `Self` | 标准页面的构造函数 |
| `page_for_render(&self)` | `Page` | 将子路由映射到其父页面 |
| `title(&self)` | `&'static str` | 路由的英文标题栏文本 |
| `localized_title(&self)` | `String` | 标题栏和状态栏使用的本地化标题 |
| `to_url(&self)` | `String` | 序列化为 `gpui-starter://` URL |
| `parse_deep_link(input)` | `Result<Self, AppError>` | 将深度链接字符串解析为路由 |
| `to_hash(&self)` | `String` | 序列化为 URL hash（如 `#/settings/notifications`），供 Web 构建使用 |
| `from_hash(hash)` | `Result<Self, AppError>` | 解析 URL hash。空 hash 返回默认路由 |

默认路由是 `AppRoute::Page(Page::Home)`，由 `Default` 实现提供。

## 渲染分发

`src/shell/root/app_root/state.rs` 中的 `AppRoot` 保存了 `active_route: AppRoute` 字段和 `pages: HashMap<Page, AnyView>`。`AppRoot::new` 对 `Page::all()` 中的每一项调用 `create_page(page, window, cx)` 来填充该映射。`unchecked_active_page_view` 查找当前激活路由对应的页面，并在未命中时回退到 Home：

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

同一文件中的 `create_page` 是按页面匹配的构造分支。模块门控页面的分支带有对应的 `cfg`。

`active_page_view` 在此基础上包了一层错误边界检查。如果自上一帧以来检测到渲染 panic，它会改而显示 `RenderErrorPage`。用户可以点击重新加载按钮或导航到其他页面离开。详见[错误边界指南](/zh/docs/error-boundaries/)。

## 切换页面

当路由未变化时，`set_route` 会提前返回。否则，它会更新 `active_route`、清除错误边界状态、将路由保存到 `AppConfig`、把焦点移到内容区域，并调用 `cx.notify()`。在 Web 端，它还会把路由写入 `location.hash`：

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

`AppConfig` 会保存到 `state.json`，因此下次启动时会恢复上次查看的页面。

`set_route` 仅在 crate 内部可见且需要窗口引用。在服务或命令中，应像 `src/services/commands.rs` 一样发送事件：

```rust
events::emit(AppEventKind::Navigate(AppRoute::page(Page::Settings)), cx);
```

侧边栏条目在点击时调用 `set_route`：

```rust
on_click: Rc::new(cx.listener(move |this, _: &ClickEvent, window, cx| {
    this.set_route(AppRoute::page(page), window, cx);
})),
```

条目的 `active` 标志为 `!self.render_error && active_page == page`。显示错误边界时，不会高亮任何侧边栏条目。

## 键盘导航

`Page::all()` 的前 9 项获得 `secondary-1` 到 `secondary-9` 快捷键。第 9 项之后的页面没有快捷键。`secondary-` 在 macOS 上是 Cmd，在 Windows、Linux 和 wasm 上是 Ctrl（见 `src/services/keys.rs`）。`AppRoot::new` 注册这些按键绑定（此处有精简）：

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

`NavigateToPage` 处理函数查找该索引处的条目并调用 `set_route`。侧边栏右键菜单中的刷新项会分发 `RefreshPage`，它调用 `cx.notify()` 并保持当前路由。

Cmd+B（Windows 和 Linux 上为 Ctrl+B）用于切换侧边栏。Cmd+K（Windows 和 Linux 上为 Ctrl+K）打开[命令启动器](/zh/docs/command-launcher/)，也可以用来跳转页面。

## 深度链接处理

所有构建都支持解析深度链接。操作系统是否用本应用打开 `gpui-starter://` 链接取决于平台：

- **Windows：** 使用默认关闭的 `platform-pack` feature 构建时，应用会在启动时注册协议（`src/platform/deep_link_registration.rs`）。
- **Linux：** 桌面入口文件 `resources/com.gpui-starter.app.desktop` 声明了该协议。只有安装该文件后才会生效，`cargo run` 不会触发。
- **macOS：** 发布打包脚本 `scripts/create-release-app.sh` 未声明该协议。

如需在未注册系统协议的情况下测试，可直接将链接作为参数传入：

```bash
cargo run -- gpui-starter://settings/notifications
```

链接到达后的处理流程：

1. `single_instance::preflight()` 返回第一个以 `gpui-starter://` 开头的命令行参数。
2. 如果已有实例在运行，链接会通过本地 IPC socket 发送给它。发送失败时，链接会追加到队列文件中。
3. 主实例向全局 `AppEventQueue` 发送 `AppEventKind::DeepLinkReceived(link)`。
4. `AppRoot` 监听该队列，并将每个链接交给 `handle_deep_link`（此处有精简）：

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

如果启用了 `auth-core` feature，`handle_deep_link` 会先将链接交给认证回调处理器。否则调用 `AppRoute::parse_deep_link`。解析错误会作为应用错误发出。

### 深度链接校验

`parse_deep_link` 在匹配路由前会执行以下校验：

1. 使用 `url` crate 进行 **URL 解析**。
2. **协议检查**：必须匹配 `APP_URL_SCHEME`（`gpui-starter`）。
3. **Host 解析**：通过 `Page::from_host(host)` 在受 `cfg` 门控的 `Page::all()` 中查找。未知 host 和已禁用功能的 host 会被拒绝。
4. **路径片段校验**：包含 `..`、等于 `.`，或包含 `/`、`\`、`<`、`>`、`|`、`"` 的片段会被拒绝。
5. **忽略查询参数**：匹配仅使用 host 和路径，查询数据不会进入分发逻辑。

### 深度链接 URL 映射表

只有页面已编译进来时，对应的 host 才能解析。默认构建接受 `home`、`form`、`settings`、`notifications`、`diagnostics`、`query-playground`、`error-playground`、`about` 和 `sign-in`。最小构建（`--no-default-features`）接受 `home`、`settings`、`error-playground` 和 `about`。其余 host 需要启用对应模块的 feature 或 `--all-features`。

| URL | 路由 |
|-----|------|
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

不支持的协议、未知 host 和未知路径会返回 `AppError::InvalidDeepLink`。

## 添加新页面

在 `src/features/pages/` 中创建视图，并从 `src/features/pages/mod.rs` 导出。然后按以下步骤注册。以下示例添加了一个 `Profile` 页面。

若要使页面成为可选项，还需在 `Cargo.toml` 中添加 feature，并在 `modules.toml` 中添加模块。该流程见 `CONTRIBUTING.md`。

### 1. 添加 Page 变体

在 `src/shell/page.rs` 中添加变体：

```rust
pub enum Page {
    Home,
    Form,
    // ...existing variants...
    Profile, // new
}
```

更新 `title`、`title_key`、`host` 和 `icon`，并将该变体加入 `all()`。对于可选页面，在 `all()` 的条目上添加 `#[cfg(feature = "...")]`，不要对枚举变体本身加门控。在 `locales/en.yml` 和 `locales/zh-CN.yml` 中都添加 `nav_*` 键。两个文件的键不一致时，`tests/qa_localization.rs` 会失败。

### 2. 添加 AppRoute 映射（仅限子路由）

普通页面无需修改 `src/shell/route.rs`。`to_url` 会构建 `gpui-starter://{page.host()}`，`parse_deep_link` 会通过 `Page::from_host` 解析 host。子路由需要在 `parse_deep_link` 的 `match` 中靠近 `SettingsNotifications` 的位置添加分支：

```rust
// In parse_deep_link match:
(Page::Settings, ["notifications"]) => Ok(Self::SettingsNotifications),
```

### 3. 添加渲染分支

在 `src/shell/root/app_root/state.rs` 中导入页面，并在 `create_page` 中添加构建该页面的分支。对于可选页面，在两处加上相同的 `cfg`：

```rust
Page::Profile => Some(cx.new(|cx| ProfilePage::new(window, cx)).into()),
```

如果 `title`、`title_key`、`host` 或 `icon` 缺少分支，编译器会报错。`create_page` 以 `_ => None` 结尾，因此缺少渲染分支仍可通过编译，但该页面不会被加入页面映射，视图会回退到 Home。

## 测试路由

`src/shell/route.test.rs` 覆盖了合法深度链接、未知 host、路径遍历和协议校验。`to_hash_round_trips_every_page` 和 `every_page_host_parses_as_a_deep_link` 会遍历 `Page::all()`，因此新页面会自动纳入检查。第二个测试还会在两个页面共用同一个 host 时失败。

`tests/e2e_navigation.rs` 中的 `test_sidebar_pages_exist` 会将 `Page::all()` 与手写列表进行比对。请将新页面添加到该列表中，否则测试会失败。同时为新的深度链接补充测试用例：

```rust
#[test]
fn parse_profile_deep_link() {
    let route = AppRoute::parse_deep_link("gpui-starter://profile").unwrap();
    assert_eq!(route, AppRoute::Page(Page::Profile));
}
```

关于测试 GPUI 应用的更多信息，请参阅[测试指南](/zh/docs/testing/)。
