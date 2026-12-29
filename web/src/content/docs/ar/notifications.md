---
title: "إشعارات سطح المكتب في Rust باستخدام GPUI"
label: "الإشعارات"
description: "أرسل إشعارات أصلية من تطبيق GPUI على macOS وWindows وLinux والويب، مع خلفيات احتياطية وأزرار إجراءات وردود وصندوق وارد محفوظ."
---

ترسل وحدة الإشعارات (`src/services/notifications/`) إشعارات سطح المكتب عبر واجهات برمجة التطبيقات الأصلية لنظام التشغيل. إذا فشلت الخلفية الأساسية، تحاول استخدام الخلفية الثانوية. وإذا فشلت كلتاهما، يُوسَم ناتج الإرسال بأنه متدهور (`degraded`)، ويعرض طلب `ForegroundOnly` إشعارًا منبثقًا داخل التطبيق. تُسجَّل كل محاولة إرسال في صندوق وارد دائم.

تقع الوحدة خلف ميزة Cargo المسماة `notifications`، والتي تفعّلها `standard` و`full`. تضيف ميزة `notifications-portal` خلفية بوابة XDG لبناءات Linux المعزولة مثل Flatpak وSnap.

للاطلاع على خلفية التصميم، راجع [مقال مدونة الإشعارات](/blog/notifications-rust-desktop-tutorial/).

## بنية الوحدة

```tree
src/services/notifications/
├── mod.rs                 # Public API re-exports
├── inbox.rs               # Persistent inbox store (NotificationInboxState)
├── service/
│   ├── api.rs             # initialize, send_from_window, permission and settings functions
│   ├── backend_service.rs # NotificationService, runtime snapshot, fallback chain
│   ├── mod.rs             # Service re-exports
│   └── types.rs           # Request, capability, permission and result types
└── backend/
    ├── mod.rs             # NotificationBackend trait
    ├── user_notify.rs     # Primary backend on macOS and Windows
    ├── win_toast.rs       # Windows toast XML, called by user_notify.rs
    ├── notify_rust.rs     # Secondary backend on native targets
    ├── portal.rs          # XDG portal backend (notifications-portal feature, sandboxed Linux)
    └── web.rs             # Browser backend (wasm)
```

صفحة صندوق الوارد هي `src/features/pages/notifications.rs`.

## السمة NotificationBackend

تنفذ كل خلفية هذه السمة:

```rust
#[async_trait]
pub trait NotificationBackend: Send + Sync {
    fn kind(&self) -> NotificationBackendKind;
    fn capabilities(&self) -> NotificationCapabilities;
    async fn refresh_permission_state(&self) -> NotificationPermissionState;
    async fn request_permission(&self) -> NotificationPermissionState;
    async fn send(&self, request: &NotificationRequest) -> anyhow::Result<()>;
}
```

يحتوي `NotificationService` على خانتين. `primary` من النوع `Option<Arc<dyn NotificationBackend>>` لأن المنصة قد لا تملك خلفية أساسية. أما `secondary` فمضبوطة دائمًا: `NotifyRustBackend` على الأهداف الأصلية ونموذج صوري (stub) على wasm. عند الإرسال، تحاول الخدمة الخلفية الأساسية ثم الثانوية. إذا فشلت كلتاهما، تكون الخلفية في النتيجة `UiOnly` وتكون `degraded: true`.

## اختيار الخلفية

| الخلفية | الحزمة | متى تُستخدم | تفاعلية | واجهة الأذونات |
|---------|--------|--------------|---------|----------------|
| `UserNotifyBackend` | `user-notify` على macOS، و`windows` على Windows | أساسية على macOS وWindows | نعم | macOS فقط |
| `NotifyRustBackend` | `notify-rust` | أساسية على Linux غير المعزول. ثانوية على جميع المنصات الأصلية. | لا | لا |
| `PortalBackend` | `ashpd` | أساسية على Linux المعزول مع `notifications-portal` | لا | لا |
| `WebNotificationBackend` | `web-sys` | أساسية في بناءات wasm | لا | نعم |
| إشعار داخل التطبيق | `gpui-kit` | بديل احتياطي عند فشل التسليم الأصلي (طلبات `ForegroundOnly`) | لا | لا |

يختار `NotificationService::new()` الخلفية الأساسية عند بدء التشغيل:

- macOS وWindows: `UserNotifyBackend::new()`. على macOS تفشل بدون معرّف حزمة (bundle identifier) أو عند تعذّر تسجيل فئات الإشعارات.
- Linux: `PortalBackend` عندما يعمل التطبيق داخل بيئة معزولة وتكون `notifications-portal` مفعّلة. وإلا فلا توجد خلفية أساسية.
- wasm: `WebNotificationBackend`.

إذا تعذّر إنشاء الخلفية الأساسية، تبقى خانتها `None`، ويُسجَّل الخطأ ويُخزَّن في `last_backend_error`.

### قدرات الخلفية

```rust
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NotificationCapabilities {
    pub can_request_permission: bool,
    pub can_read_permission_state: bool,
    pub can_send_immediate_native: bool,
    pub can_send_interactive: bool,
    pub requires_packaged_runtime: bool,
}
```

| القدرة | UserNotify (macOS) | UserNotify (Windows) | NotifyRust (Linux) | NotifyRust (Windows) |
|--------|--------------------|----------------------|--------------------|----------------------|
| `can_request_permission` | نعم | لا | لا | لا |
| `can_read_permission_state` | نعم | لا | لا | لا |
| `can_send_immediate_native` | نعم | نعم | نعم | نعم |
| `can_send_interactive` | نعم | نعم | لا | لا |
| `requires_packaged_runtime` | نعم | لا | لا | نعم |

تُبلّغ `PortalBackend` عن قيم NotifyRust (Linux) نفسها، باستثناء أن `requires_packaged_runtime` هي نعم.

تعرض اللقطة (snapshot) قدرات الخلفية النشطة، وهي الخلفية الأساسية إن وُجدت. استخدم `snapshot(cx).capabilities` لإظهار أو إخفاء عناصر الواجهة مثل زر "طلب الإذن".

### ما يعمل على كل منصة

يغطي هذا الجدول المسار الأساسي على كل منصة، وهو `NotifyRustBackend` على Linux خارج البيئة المعزولة.

| الميزة | macOS (تطبيق محزوم) | Windows | Linux | Linux portal | الويب |
|--------|---------------------|---------|-------|--------------|-------|
| أزرار الفتح والتأجيل | نعم | نعم | لا | لا | لا |
| حقل نص الرد | نعم | نعم | لا | لا | لا |
| `play_sound` | بلا أثر | نعم | نعم | بلا أثر | `false` يجعل الإشعار صامتًا |
| `thread_id` | يجمّع الإشعارات | المعرّف المكرر يستبدل الإشعار السابق | غير مستخدم | غير مستخدم | وسم الإشعار |

- **macOS:** يسجّل `user_notify.rs` فئات الإجراءات والردود لدى النظام عبر حزمة `user-notify`.
- **Windows:** يكتب `win_toast.rs` الأزرار وحقل الرد داخل XML الخاص بكل إشعار. حزمة `user-notify` ليست تبعية على Windows.
- **البديل الاحتياطي:** يتجاهل `NotifyRustBackend` الفئة على جميع المنصات، لذا فإن أي إرسال يعود إليه احتياطيًا لا يحتوي على أزرار.

لا يؤدي النقر على زر أو إرسال رد إلى تغيير أي شيء في التطبيق بعد. تسجّل معالجات الاستجابة فقط `native notification response` مع معرّف الإجراء (`settings.open` أو `settings.snooze` أو `settings.reply`) وأي نص رد. للتصرف بناءً على الاستجابة، وسّع المعالج الذي يثبّته `UserNotifyBackend::new()` في `backend/user_notify.rs`.

على Windows، يضبط `src/platform/toast_identity.rs` معرّف التطبيق `com.gpui-starter.app` وينشئ اختصارًا في قائمة ابدأ عند بدء التشغيل. إذا فشل ذلك، يسجّل التطبيق تحذيرًا ويستمر.

## التعامل مع الأذونات

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotificationPermissionState {
    Unknown,
    Unsupported,
    Unavailable(String),
    NotDetermined,
    Denied,
    Authorized,
}
```

| المنصة | الخلفية | حالة الإذن |
|--------|---------|------------|
| macOS، تطبيق محزوم | `UserNotifyBackend` | يقرأ إعدادات `UNUserNotificationCenter`. يحوّلها إلى `Authorized` أو `Denied` أو `NotDetermined`، وأي حالة أخرى إلى `Unavailable`. يطلب الإذن عبر `first_time_ask_for_notification_permission`. |
| macOS، بدون معرّف حزمة | `NotifyRustBackend` | `Unavailable` مع خطأ الخلفية الأساسية. |
| Windows | `UserNotifyBackend` | `Unsupported` |
| Linux | `NotifyRustBackend` أو `PortalBackend` | `Unsupported`. لا يوجد نموذج أذونات. |

على macOS، يأتي معرّف الحزمة من التطبيق المحزوم. شغّل التطبيق عبر `scripts/macos-dev-app.sh` وليس `cargo run`.

لطلب الإذن من نافذة:

```rust
notifications::request_permission_from_window(window, cx);
```

على macOS يعرض الاستدعاء الأول مربع حوار إذن النظام. تُخزَّن النتيجة في اللقطة، وتُسجَّل في صندوق الوارد، وتُعرض كرسالة داخل التطبيق.

لفتح إعدادات إشعارات النظام:

```rust
notifications::open_system_settings(cx);
```

على macOS يفتح هذا `x-apple.systempreferences:com.apple.Notifications-Settings.extension`. على Linux يشغّل `gnome-control-center notifications` ويعود احتياطيًا إلى `xdg-open settings://notifications`. على Windows يفتح `ms-settings:notifications`. إذا فشل الأمر، يُخزَّن الخطأ في `last_backend_error`. على المنصات الأخرى تضبط الدالة `last_backend_error` دون محاولة فتح أي شيء.

## صندوق وارد الإشعارات

تُسجَّل محاولات الإرسال وطلبات الأذونات وتغييرات الإعدادات في صندوق الوارد، وكذلك بعض أحداث أداة التحديث. يُحفظ صندوق الوارد في المتغير العام GPUI المسمى `NotificationInboxState` ويُكتب في `state.json` داخل دليل إعدادات التطبيق. تمر عمليات الحفظ عبر الكتابة المؤجلة (debounced write) لمخزن الإعدادات.

### عنصر صندوق الوارد

```rust
pub struct NotificationInboxItem {
    pub id: NotificationId,
    pub created_at: AppTimestamp,
    pub title: String,
    pub body: String,
    pub read: bool,
    pub backend: String,           // "user-notify", "notify-rust", "xdg-portal", "web-notification", "in-app only"
    pub error_summary: Option<String>,
}
```

لا يخزّن العنصر `delivered_natively` أو `degraded`. اقرأهما من نتيجة الإرسال.

### عمليات صندوق الوارد

| الدالة | الوصف |
|--------|-------|
| `inbox::initialize(cx)` | تحميل صندوق الوارد المحفوظ وتثبيت المتغير العام. يستدعيها التطبيق قبل `notifications::initialize`. |
| `inbox::with_items(cx, f)` | تشغيل `f` على العناصر دون نسخها. |
| `inbox::unread_count(cx)` | عدّ العناصر غير المقروءة. |
| `inbox::record(item, cx)` | إدراج عنصر في المقدمة والحفظ. |
| `inbox::mark_all_read(cx)` | تعليم جميع العناصر كمقروءة والحفظ. |
| `inbox::clear_all(cx)` | إزالة جميع العناصر والحفظ. |

يحتفظ صندوق الوارد بحد أقصى 200 عنصر (`MAX_INBOX_ITEMS`). تُحذف العناصر التي تتجاوز هذا الحد من النهاية عند كل تغيير.

### التكامل مع الشريط الجانبي

تعرض `src/features/pages/notifications.rs` صندوق الوارد. تراقب `NotificationInboxState` وتعرض عدد العناصر غير المقروءة، ولكل عنصر طابعه الزمني وخلفيته وحالة قراءته والخطأ إن وُجد. تحتوي على زري تعليم الكل كمقروء ومسح الكل. يعرض شريط الحالة عدد العناصر غير المقروءة أيضًا. لتسجيل صفحة في الشريط الجانبي، راجع [دليل التوجيه](/ar/docs/routing/).

## إرسال إشعار

أنشئ `NotificationRequest` واستدعِ `send_from_window`:

```rust
use crate::notifications::{NotificationRequest, send_from_window};

let request = NotificationRequest::foreground("Download complete", "save.zip is ready");
send_from_window(request, window, cx);
```

تُطلق `send_from_window` عملية الإرسال وتعود فورًا. تُطبَّق النتيجة على اللقطة وتُسجَّل في صندوق الوارد عند انتهاء الإرسال.

### دوال بناء الطلبات

| الدالة | حالة الاستخدام |
|--------|----------------|
| `foreground(title, body)` | أهمية `ForegroundOnly`. يطلب صوتًا. |
| `action_buttons(title, body)` | يضبط فئة الإجراءات مع زري الفتح والتأجيل. تظهر على macOS وWindows. |
| `reply(title, body)` | يضبط فئة الرد مع حقل نص. تظهر على macOS وWindows. |
| `background_worthy(title, body)` | أهمية `BackgroundWorthy`. لا يظهر إشعار داخل التطبيق عند فشل التسليم الأصلي. |
| `test_notification(title, body)` | أهمية `BackgroundWorthy`، ويعرض دائمًا رسالة داخل التطبيق. |

### حقول الطلب

```rust
pub struct NotificationRequest {
    pub title: SharedString,
    pub body: SharedString,
    pub play_sound: bool,          // default: true; no effect on macOS
    pub thread_id: Option<String>, // see the platform table above
    pub category: Option<String>,  // maps to interactive action sets
    pub prefer_native: bool,       // default: true; false skips native delivery
    pub importance: NotificationImportance,
    pub force_in_app_feedback: bool, // show an in-app message even when native delivery succeeds
}
```

### مستويات الأهمية

| المستوى | السلوك |
|---------|--------|
| `ForegroundOnly` | إذا فشل التسليم الأصلي، يظهر إشعار منبثق داخل التطبيق عبر `window.push_notification`. |
| `BackgroundWorthy` | لا يظهر إشعار داخل التطبيق عند فشل التسليم الأصلي. استخدمه لفحوصات التحديث وحالة المزامنة وأحداث الخلفية الأخرى. على Linux يُرسل بدرجة إلحاح critical، فيتجاوز وضع عدم الإزعاج. |

### مسار الإرسال

1. تقرأ `send_from_window` قيمة `enabled_by_user` وحالة الإذن. يكون الإرسال معطّلًا عندما يعطّله المستخدم أو تكون حالة الإذن `Denied`.
2. عندما يكون الإرسال معطّلًا، أو تكون `prefer_native` تساوي `false`، تعيد `send` نتيجة `UiOnly` دون استدعاء أي خلفية. ويظل الإشعار داخل التطبيق وإدخال صندوق الوارد يحدثان.
3. وإلا تُجرَّب الخلفية الأساسية.
4. إذا فشلت الخلفية الأساسية أو لم تكن موجودة، تُجرَّب الخلفية الثانوية.
5. يسجّل عنصر صندوق الوارد الخلفية المستخدمة وأي ملخص خطأ.
6. يظهر إشعار منبثق داخل التطبيق عندما تكون `force_in_app_feedback` مفعّلة، أو عندما يفشل التسليم الأصلي وتكون الأهمية `ForegroundOnly`.

لكل استدعاء خلفية مهلة 15 ثانية. يُعدّ انتهاء المهلة أو الـ panic فشلًا. تعني `delivered_natively` أن الخلفية قبلت الإشعار. لا يزال بإمكان نظام التشغيل إخفاء اللافتة، مثلًا في وضع عدم الإزعاج، لذا فهي لا تؤكد أن المستخدم شاهد الإشعار.

### نتيجة الإرسال

```rust
pub struct NotificationSendResult {
    pub backend_used: NotificationBackendKind,
    pub degraded: bool,
    pub delivered_natively: bool,
    pub error_summary: Option<SharedString>,
    pub importance: NotificationImportance,
}
```

تكون `degraded` تساوي `true` عندما تفشل الخلفية الأساسية وتسلّم الثانوية، أو عندما تفشل جميع الخلفيات، أو عندما يُتخطى طلب `BackgroundWorthy` دون محاولة أصلية. يحتوي الحقل `degraded_reason` في اللقطة على الرسالة المخصصة لواجهة الإعدادات.

## التهيئة

استدعِ دالتي التهيئة أثناء بدء تشغيل التطبيق. يفعل `src/app/init.rs` ذلك خلف ميزة `notifications`، ببدء صندوق الوارد أولًا:

```rust
notifications::inbox::initialize(cx);
notifications::initialize(cx);
```

تقوم `notifications::initialize` بأربعة أشياء:

1. إنشاء `NotificationService` واختيار الخلفيات.
2. بناء `NotificationRuntimeSnapshot` وتثبيت `NativeNotificationState` كمتغير عام في GPUI.
3. نشر القدرة `native_notifications`.
4. بدء تحديث غير متزامن للأذونات. على Linux تفحص أيضًا خدمة الإشعارات عبر D-Bus. إذا لم تمتلك أي خدمة الاسم `org.freedesktop.Notifications`، يوضح `degraded_reason` ذلك.

### لقطة وقت التشغيل

```rust
pub fn snapshot(cx: &App) -> NotificationRuntimeSnapshot {
    cx.global::<NativeNotificationState>().snapshot.clone()
}
```

تحتوي اللقطة على الحقول التالية: `enabled_by_user` و`permission` و`active_backend` و`capabilities` و`last_backend_error` و`degraded_reason` و`daemon_present` و`daemon_capabilities`. استخدمها لتشغيل واجهة الحالة في صفحات الإعدادات.

## تبديل الإشعارات أثناء التشغيل

```rust
// Disable native notifications
notifications::set_native_notifications_enabled(false, cx);

// Re-enable
notifications::set_native_notifications_enabled(true, cx);
```

يحفظ هذا إعداد `native_notifications_enabled`، ويحدّث اللقطة والقدرة، ويسجّل إدخال إعدادات في صندوق الوارد.

## إضافة خلفية مخصصة

أضف خلفية لمنصة أو خدمة لا تغطيها الخلفيات المدمجة.

### الخطوة 1: إنشاء ملف الخلفية

أنشئ `src/services/notifications/backend/my_backend.rs`:

```rust
use async_trait::async_trait;
use super::NotificationBackend;
use crate::notifications::{
    NotificationBackendKind, NotificationCapabilities,
    NotificationPermissionState, NotificationRequest,
};

pub struct MyBackend;

#[async_trait]
impl NotificationBackend for MyBackend {
    fn kind(&self) -> NotificationBackendKind {
        NotificationBackendKind::UiOnly // or add a new variant to the enum
    }

    fn capabilities(&self) -> NotificationCapabilities {
        NotificationCapabilities {
            can_request_permission: false,
            can_read_permission_state: false,
            can_send_immediate_native: true,
            can_send_interactive: false,
            requires_packaged_runtime: false,
        }
    }

    async fn refresh_permission_state(&self) -> NotificationPermissionState {
        NotificationPermissionState::Unsupported
    }

    async fn request_permission(&self) -> NotificationPermissionState {
        NotificationPermissionState::Unsupported
    }

    async fn send(&self, request: &NotificationRequest) -> anyhow::Result<()> {
        // Your delivery logic here
        Ok(())
    }
}
```

يحتاج أي متغير جديد في `NotificationBackendKind` أيضًا إلى فرع `Display` في `service/types.rs`.

### الخطوة 2: تسجيل الوحدة

في `backend/mod.rs`:

```rust
mod my_backend;
pub use my_backend::MyBackend;
```

### الخطوة 3: ربطها بالخدمة

في `select_primary_backend()` داخل `service/backend_service.rs`، أعِد خلفيتك للمنصة المستهدفة. أضف هذا قرب أعلى الدالة:

```rust
#[cfg(target_os = "my_platform")]
return (Some(Arc::new(MyBackend) as Arc<dyn NotificationBackend>), None);
```

تحاول `NotificationService::send()` الخلفية الأساسية ثم الثانوية. مرّ بحلقة على `Vec` من الخلفيات في `send()` إذا كنت تحتاج إلى طبقات إضافية.

## اختبار الإشعارات

لا تحتاج الاختبارات إلى إشعارات نظام تشغيل حقيقية. ابنِ الخدمة باستخدام `NotificationService::with_backends(primary, secondary, None, None)` وخلفيات وهمية. ثبّتها في `NativeNotificationState` مع لقطة من `NotificationRuntimeSnapshot::new`. ثم استدعِ `send_from_window` وتحقق من صندوق الوارد باستخدام `inbox::with_items`. للاطلاع على بيئة الاختبار ومحاكاة المتغيرات العامة، راجع صفحة [الاختبارات](/ar/docs/testing/).

تستخدم أحداث السجل الهدف `gpui_starter::notifications`. ويستخدم بعضها أهدافًا فرعية مثل `gpui_starter::notifications::user_notify`.

## أنماط شائعة

### إظهار إشعار بعد مهمة طويلة

```rust
let window_handle = window.window_handle();
cx.spawn(async move |cx| {
    some_async_work().await;
    cx.update(|cx| {
        let _ = cx.update_window(window_handle, |_, window, cx| {
            let request = NotificationRequest::foreground("Task done", "Your file has been exported");
            send_from_window(request, window, cx);
        });
    });
}).detach();
```

### إظهار الأزرار التفاعلية بشرط

تحقق من `can_send_interactive` قبل عرض الإجراءات أو الرد. تكون قيمتها صحيحة عندما تكون `UserNotifyBackend` نشطة، على macOS وWindows.

```rust
let snap = notifications::snapshot(cx);
if snap.capabilities.can_send_interactive {
    let request = NotificationRequest::action_buttons("New message", "From: Alice");
    send_from_window(request, window, cx);
} else {
    let request = NotificationRequest::foreground("New message", "From: Alice");
    send_from_window(request, window, cx);
}
```

### عرض عدد الرسائل غير المقروءة في صندوق الوارد

```rust
let unread = notifications::inbox::unread_count(cx);
// Use `unread` to render a badge next to the Notifications nav item
```
