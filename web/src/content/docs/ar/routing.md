---
title: "التوجيه في GPUI: الصفحات والشريط الجانبي والروابط العميقة"
label: التوجيه
description: "كيف يوجّه gpui-starter بين صفحات GPUI باستخدام تعدادات Rust: نوعا Page وAppRoute، الشريط الجانبي، اختصارات الصفحات، الروابط العميقة، وخطوات إضافة صفحة جديدة."
---

يعتمد gpui-starter في التوجيه على تعدادين (enum). يسرد `Page` العروض الرئيسية في الشريط الجانبي. ويغلّف `AppRoute` قيمة `Page`، ويضيف المسارات الفرعية، ويحلّل الروابط العميقة. توجد الأنواع في `src/shell/page.rs` و`src/shell/route.rs`. وتوجد حالة التنقّل والعرض في `src/shell/root/app_root/`. لا يستخدم المشروع أي حزمة توجيه (router crate).

## التعداد Page

يعرّف الملف `src/shell/page.rs` متغيّراً واحداً لكل عرض رئيسي:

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

| الدالة | نوع الإرجاع | الوظيفة |
|--------|-------------|---------|
| `title(&self)` | `&'static str` | التسمية الإنجليزية، تُستخدم في السجلات وكقيمة احتياطية |
| `localized_title(&self)` | `String` | التسمية المترجمة للشريط الجانبي والترويسة |
| `icon(&self)` | `IconName` | الأيقونة المعروضة بجانب عنصر الشريط الجانبي |
| `all()` | `&'static [Page]` | القائمة المرتّبة التي يُبنى منها الشريط الجانبي. لا تُدرج الصفحات المرتبطة بوحدات إلا عند تفعيل ميزتها |
| `host()` | `&'static str` | مقطع المضيف (host) في الرابط العميق للصفحة |
| `from_host(host)` | `Option<Page>` | الدالة العكسية لـ `host()` ضمن `Page::all()`. تُحل الروابط العميقة من خلالها |
| `title_key()` | `&'static str` | مفتاح الترجمة للعنوان المحلي |

يحتوي التعداد دائماً على جميع المتغيرات الـ 25. وتُرجع `Page::all()` الصفحات المُجمّعة فقط: 9 في البناء الافتراضي، و4 مع `--no-default-features`، و25 مع `--all-features`.

## النوع AppRoute

يعرّف الملف `src/shell/route.rs` النوع `AppRoute`:

```rust
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppRoute {
    Page(Page),
    SettingsNotifications,
}
```

تُحوَّل القيمة `SettingsNotifications` إلى `Page::Settings` عبر `page_for_render()`. تُعرض صفحة الإعدادات، ويمكن للشيفرة البرمجية مع ذلك معرفة أن القسم الفرعي للإشعارات هو المحدّد.

| الدالة | نوع الإرجاع | الوظيفة |
|--------|-------------|---------|
| `page(page)` | `Self` | دالة بناء لصفحة قياسية |
| `page_for_render(&self)` | `Page` | تحوّل المسار الفرعي إلى صفحته الأب |
| `title(&self)` | `&'static str` | العنوان الإنجليزي للترويسة للمسار |
| `localized_title(&self)` | `String` | العنوان المترجم للترويسة وشريط الحالة |
| `to_url(&self)` | `String` | تسلسل المسار إلى رابط `gpui-starter://` |
| `parse_deep_link(input)` | `Result<Self, AppError>` | تحلّل سلسلة رابط عميق إلى مسار |
| `to_hash(&self)` | `String` | تسلسل المسار إلى تجزئة URL مثل `#/settings/notifications` لبناء الويب |
| `from_hash(hash)` | `Result<Self, AppError>` | تحلّل تجزئة URL. تُرجع التجزئة الفارغة المسار الافتراضي |

المسار الافتراضي هو `AppRoute::Page(Page::Home)`، من تطبيق السمة `Default`.

## توجيه العرض

يخزّن `AppRoot` في `src/shell/root/app_root/state.rs` حقل `active_route: AppRoute` وحقل `pages: HashMap<Page, AnyView>`. يملأ `AppRoot::new` الخريطة باستدعاء `create_page(page, window, cx)` لكل عنصر في `Page::all()`. تبحث `unchecked_active_page_view` عن الصفحة المقابلة للمسار النشط وتعود إلى الصفحة الرئيسية كخيار احتياطي:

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

تُعد `create_page` في الملف نفسه تعبير `match` لبناء كل صفحة. وتحمل فروع الصفحات المرتبطة بوحدات سمة `cfg` المطابقة لها.

تغلّف `active_page_view` هذا الاستدعاء بفحص حد الخطأ (error boundary). إذا رُصد انهيار في العرض (render panic) منذ الإطار الأخير، تُعرض `RenderErrorPage` بدلاً من الصفحة. ويمكن للمستخدم الخروج منها عبر زر إعادة التحميل أو الانتقال إلى صفحة أخرى. راجع دليل [حدود الأخطاء](/ar/docs/error-boundaries/).

## تغيير الصفحات

تعود الدالة `set_route` مبكراً إذا لم يتغير المسار. وإلا فإنها تحدّث `active_route`، وتزيل أي حد خطأ، وتحفظ المسار في `AppConfig`، وتنقل التركيز إلى منطقة المحتوى، وتستدعي `cx.notify()`. وعلى الويب تدفع المسار أيضاً إلى `location.hash`:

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

يُحفظ `AppConfig` في `state.json`، لذا تُستعاد آخر صفحة معروضة عند التشغيل التالي.

الدالة `set_route` داخلية في الحزمة وتتطلب نافذة. من داخل خدمة أو أمر، أرسل حدثاً بدلاً من ذلك، كما يفعل `src/services/commands.rs`:

```rust
events::emit(AppEventKind::Navigate(AppRoute::page(Page::Settings)), cx);
```

تستدعي عناصر الشريط الجانبي الدالة `set_route` عند النقر:

```rust
on_click: Rc::new(cx.listener(move |this, _: &ClickEvent, window, cx| {
    this.set_route(AppRoute::page(page), window, cx);
})),
```

قيمة العلم `active` للعنصر هي `!self.render_error && active_page == page`. وأثناء عرض حد الخطأ، لا يُبرَز أي عنصر في الشريط الجانبي.

## التنقّل بلوحة المفاتيح

تحصل العناصر التسعة الأولى في `Page::all()` على الاختصارات من `secondary-1` إلى `secondary-9`. ولا تحصل الصفحات بعد التاسعة على اختصار. يمثّل `secondary-` مفتاح Cmd على macOS وCtrl على Windows وLinux وwasm (راجع `src/services/keys.rs`). يسجّل `AppRoot::new` الارتباطات (مختصرة هنا):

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

يبحث معالج `NavigateToPage` عن العنصر عند ذلك الفهرس ويستدعي `set_route`. وتحتوي قائمة السياق في الشريط الجانبي على عنصر تحديث يرسل `RefreshPage`، فيستدعي `cx.notify()` مع الإبقاء على المسار الحالي.

يبدّل Cmd+B (أو Ctrl+B على Windows وLinux) الشريط الجانبي. ويفتح Cmd+K (أو Ctrl+K على Windows وLinux) [مُشغّل الأوامر](/ar/docs/command-launcher/)، الذي يتيح التنقّل بين الصفحات أيضاً.

## معالجة الروابط العميقة

يعمل التحليل في كل بناء. أما فتح نظام التشغيل لروابط `gpui-starter://` باستخدام التطبيق فيعتمد على المنصة:

- **Windows:** يسجّل التطبيق المخطط عند بدء التشغيل عند البناء بميزة `platform-pack` المعطّلة افتراضياً (`src/platform/deep_link_registration.rs`).
- **Linux:** يصرّح ملف سطح المكتب `resources/com.gpui-starter.app.desktop` عن المخطط. يسري ذلك عند تثبيت الملف، لا عند تشغيل `cargo run`.
- **macOS:** لا يصرّح سكربت حزمة الإصدار `scripts/create-release-app.sh` عن المخطط.

للاختبار دون تسجيل على مستوى النظام، مرّر الرابط كمعامل:

```bash
cargo run -- gpui-starter://settings/notifications
```

عند وصول رابط:

1. تُرجع `single_instance::preflight()` أول معامل في سطر الأوامر يبدأ بـ `gpui-starter://`.
2. إذا كانت هناك نسخة أخرى تعمل بالفعل، يُرسل الرابط إليها عبر مقبس IPC محلي. وإذا فشل ذلك، يُضاف الرابط إلى ملف قائمة انتظار.
3. ترسل النسخة الأساسية الحدث `AppEventKind::DeepLinkReceived(link)` إلى `AppEventQueue` العام.
4. يراقب `AppRoot` قائمة الانتظار ويمرّر كل رابط إلى `handle_deep_link` (مختصرة هنا):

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

يعرض `handle_deep_link` الرابط أولاً على معالج رد نداء المصادقة إذا كانت ميزة `auth-core` مفعّلة. وإلا فإنه يستدعي `AppRoute::parse_deep_link`. ويُرسل خطأ التحليل كخطأ تطبيق.

### التحقق من الروابط العميقة

تتحقق `parse_deep_link` من الرابط قبل مطابقته مع مسار:

1. **تحليل URL** باستخدام حزمة `url`.
2. **التحقق من المخطط** مقارنةً بـ `APP_URL_SCHEME` (`gpui-starter`).
3. **حل المضيف (host)** عبر `Page::from_host(host)` ضمن `Page::all()` المُقيّدة بسمات `cfg`. تُرفض المضيفات المجهولة ومضيفات الميزات المعطّلة.
4. **التحقق من مقاطع المسار.** يُرفض المقطع إذا احتوى على `..`، أو ساوى `.`، أو احتوى على `/` أو `\` أو `<` أو `>` أو `|` أو `"`.
5. **تجاهل معاملات الاستعلام.** تعتمد المطابقة على المضيف والمسار فقط، فلا تصل بيانات الاستعلام إلى التوجيه.

### خريطة روابط الروابط العميقة

لا يُحل المضيف إلا إذا كانت صفحته مُجمّعة. يقبل البناء الافتراضي المضيفات `home` و`form` و`settings` و`notifications` و`diagnostics` و`query-playground` و`error-playground` و`about` و`sign-in`. ويقبل البناء الأدنى (`--no-default-features`) المضيفات `home` و`settings` و`error-playground` و`about`. وتحتاج المضيفات الأخرى إلى ميزة وحدتها أو `--all-features`.

| الرابط | المسار |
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

تُرجع المخططات غير المدعومة والمضيفات المجهولة والمسارات المجهولة القيمة `AppError::InvalidDeepLink`.

## إضافة صفحة جديدة

أنشئ العرض في `src/features/pages/` وصدّره من `src/features/pages/mod.rs`. ثم سجّله وفق الخطوات التالية. تضيف الأمثلة صفحة `Profile`.

لجعل الصفحة اختيارية، أضف أيضاً ميزة إلى `Cargo.toml` ووحدة إلى `modules.toml`. يغطي `CONTRIBUTING.md` ذلك المسار.

### 1. إضافة متغير إلى Page

في `src/shell/page.rs`، أضف المتغير:

```rust
pub enum Page {
    Home,
    Form,
    // ...existing variants...
    Profile, // new
}
```

حدّث `title` و`title_key` و`host` و`icon`، وأضف المتغير إلى `all()`. للصفحة الاختيارية، ضع `#[cfg(feature = "...")]` على عنصرها في `all()`. لا يُقيّد متغير التعداد نفسه. أضف مفتاح `nav_*` إلى كلٍّ من `locales/en.yml` و`locales/zh-CN.yml`. يفشل `tests/qa_localization.rs` إذا لم تتطابق المفاتيح بين الملفين.

### 2. إضافة تعيين في AppRoute (للمسارات الفرعية فقط)

لا تحتاج الصفحات العادية إلى أي تعديل في `src/shell/route.rs`. تبني `to_url` الرابط `gpui-starter://{page.host()}`، وتحل `parse_deep_link` المضيف عبر `Page::from_host`. يحتاج المسار الفرعي إلى فرع `match` في `parse_deep_link` بجانب `SettingsNotifications`:

```rust
// In parse_deep_link match:
(Page::Settings, ["notifications"]) => Ok(Self::SettingsNotifications),
```

### 3. إضافة فرع العرض

في `src/shell/root/app_root/state.rs`، استورد الصفحة وأضف فرعاً في `create_page` لبنائها. للصفحة الاختيارية، ضع سمة `cfg` نفسها على كليهما:

```rust
Page::Profile => Some(cx.new(|cx| ProfilePage::new(window, cx)).into()),
```

ينبّه المترجم إلى الفروع المفقودة في `title` و`title_key` و`host` و`icon`. أما `create_page` فتنتهي بـ `_ => None`، لذا يُترجَم الكود عند غياب فرع العرض، وتُستثنى الصفحة من خريطة الصفحات ويعود العرض إلى الصفحة الرئيسية.

## اختبار المسارات

يغطي `src/shell/route.test.rs` الروابط العميقة الصالحة، والمضيفات المجهولة، واجتياز المسار، والتحقق من المخطط. يمر الاختباران `to_hash_round_trips_every_page` و`every_page_host_parses_as_a_deep_link` على جميع عناصر `Page::all()`، لذا تُفحص الصفحة الجديدة تلقائياً. ويفشل الاختبار الثاني أيضاً إذا تشاركت صفحتان نفس المضيف.

يقارن `test_sidebar_pages_exist` في `tests/e2e_navigation.rs` قيمة `Page::all()` بقائمة مكتوبة يدوياً. أضف الصفحة الجديدة إلى تلك القائمة وإلا سيفشل الاختبار. وأضف حالة اختبار للرابط العميق الجديد أيضاً:

```rust
#[test]
fn parse_profile_deep_link() {
    let route = AppRoute::parse_deep_link("gpui-starter://profile").unwrap();
    assert_eq!(route, AppRoute::Page(Page::Profile));
}
```

لمزيد من التفاصيل حول اختبار تطبيقات GPUI، راجع دليل [الاختبار](/ar/docs/testing/).
