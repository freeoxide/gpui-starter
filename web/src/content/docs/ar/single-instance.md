---
title: "تطبيق سطح مكتب Rust بنسخة واحدة مع الروابط العميقة"
label: النسخة الواحدة والروابط العميقة
description: "كيف يحافظ gpui-starter على تشغيل نسخة واحدة من التطبيق: قفل عند بدء التشغيل، ومقبس محلي لإعادة توجيه الروابط العميقة، وملف قائمة انتظار كخيار احتياطي."
---

يأخذ وحدة النسخة الواحدة (single-instance) قفلاً على مستوى العملية عند بدء التشغيل. عند تشغيل نسخة ثانية، تُمرّر رابطها العميق إلى النسخة قيد التشغيل، وتطلب منها إظهار نافذتها، ثم تُغلق. بدون هذا الحاجز، يمكن لتشغيل ثانٍ أو رابط بمخطط URL أن يفتح نسخة ثانية من التطبيق بنافذتها وحلقة أحداثها الخاصة.

يوجد الكود في `src/platform/process/single_instance.rs`. ويتكون من جزأين: فحص مسبق يعمل قبل بدء بيئة تشغيل GPUI، وطبقة إعادة توجيه عبر IPC تعمل طوال مدة حياة النسخة الأساسية.

## آلية العمل

```flow
Second launch starts
  `preflight()` acquires lock via `SingleInstance`
  Lock is already held by primary instance
  Deep link argument found  # e.g. gpui-starter://settings
  Send link to primary via IPC local socket
  IPC fails? Append to queue file as fallback
  Second process exits immediately

Primary instance
  `preflight()` acquires lock successfully
  `install()` starts IPC listener + queue file poller
  Incoming deep link arrives
  Emits `AppEventKind::DeepLinkReceived(link)`
  App handles the event  # navigate, auth callback
```

يُرسل طلب إظهار النافذة سواء وُجد رابط عميق أم لا.

تحتفظ النسخة الأساسية بالقفل عبر حزمة `single_instance` (0.3.3). على macOS يكون القفل ملفًا في دليل ذاكرة التخزين المؤقت. على Linux يكون مقبس نطاق Unix مجردًا (abstract Unix domain socket). على Windows يكون mutex مسمّى. يحرّر نظام التشغيل القفل عند خروج العملية الأساسية، بما في ذلك بعد حدوث عطل، لذا لا يمنع ملف القفل المتبقي بدء التشغيل.

## الفحص المسبق

يعمل `preflight()` أولاً داخل `bootstrap()` في `src/web.rs`، التي يستدعيها `src/main.rs`. ويعيد بنية `Preflight` تخبر المستدعي بما إذا كان عليه المتابعة:

```rust
let preflight = single_instance::preflight();
if !preflight.should_start {
    // Secondary instance: deep link was forwarded, exit now.
    return;
}
let startup_runtime = preflight.runtime;
let startup_deep_link = preflight.initial_deep_link;

let app_runtime = gpui_kit::application().with_assets(crate::platform::assets::CombinedAssets::new());
app_runtime.run(move |cx| {
    app::init(cx);
    if let Some(runtime) = startup_runtime {
        single_instance::install(runtime, cx);
    }
    if let Some(link) = startup_deep_link {
        events::emit(events::AppEventKind::DeepLinkReceived(link), cx);
    }
    cx.activate(true);
    app::create_new_window("My App", cx);
});
```

يتجاوز المثال إعداد أيقونة شريط النظام (tray) الذي تنفّذه `bootstrap()` أيضًا.

تحتوي بنية `Preflight` على ثلاثة حقول:

| الحقل | النوع | الغرض |
|-------|-------|-------|
| `should_start` | `bool` | `false` فقط للنسخة الثانوية. `true` للنسخة الأساسية وعند فشل نظام القفل الفرعي. |
| `runtime` | `Option<SingleInstanceRuntime>` | موارد القفل وIPC. `None` للنسخة الثانوية أو عند فشل نظام القفل الفرعي. |
| `initial_deep_link` | `Option<String>` | أول وسيط سطر أوامر يبدأ بـ `gpui-starter://`، إن وُجد. |

إذا فشل نظام القفل الفرعي، مثلاً لأن ملف القفل لا يمكن إنشاؤه، فإن الحاجز يفشل بشكل مفتوح (fails open). يبدأ التطبيق بدون حماية النسخة الواحدة بدلاً من رفض التشغيل.

## إعادة التوجيه عبر IPC

النسخة الثانوية التي تجد القفل محجوزًا ترسل رابطها العميق إلى النسخة الأساسية عبر مقبس محلي:

```rust
fn send_forwarded_link_via_ipc(ipc_name: &str, link: &str) -> Result<(), std::io::Error> {
    let mut stream = connect_verified(ipc_name)?;
    writeln!(stream, "{link}")
}
```

يرفض كل من `connect_verified` ومستمع النسخة الأساسية الأقران الذين ينتمون إلى مستخدم آخر.

تشغّل النسخة الأساسية خيط مستمع باسم `gpui-ipc-forwarder`. يقرأ سطرًا واحدًا لكل اتصال بحد أقصى 16 KiB، مع مهلة قراءة قدرها 3 ثوانٍ حيثما تدعم المنصة ذلك (ليس على الأنابيب المسماة في Windows). تدخل الروابط العميقة في قناة بسعة 64 خانة. عند امتلاء القناة، يُسقط الرابط ويُسجَّل تحذير. تنتظر المهمة غير المتزامنة الرئيسية القناة وتُصدر `AppEventKind::DeepLinkReceived` لكل رابط.

على Linux يكون المقبس مقبسًا مجردًا باسم `com.gpui-starter.app.forwarder`. على Windows يكون أنبوبًا مسمى بالاسم نفسه. على macOS يكون الملف `$TMPDIR/gpui-starter-<uid>/forwarder.sock` داخل دليل بصلاحيات `0700` يتحقق التطبيق من ملكيته. إذا ترك عطلٌ الملف خلفه، فإن التشغيل التالي يستبدله. عند تعيين `GPUI_STARTER_SINGLE_INSTANCE_DIR`، يستخدم macOS وLinux الملف `runtime/forwarded-deep-links.sock` داخل ذلك الدليل بدلاً من ذلك.

## خيار ملف قائمة الانتظار الاحتياطي

إذا فشل إرسال رابط عميق عبر المقبس، مثلاً لأن المستمع لم يبدأ بعد، تُلحق النسخة الثانوية الرابط بملف قائمة انتظار. على Unix يُنشأ الملف بصلاحيات `0600`. تفحص النسخة الأساسية الملف كل 450 ms، وتأخذ محتوياته، وتُصدر حدثًا لكل رابط. لذلك قد ينتظر الرابط الموضوع في القائمة حتى 450 ms.

يقع ملف قائمة الانتظار في دليل ذاكرة التخزين المؤقت الخاص بالمنصة:

- **macOS:** `~/Library/Caches/com.gpui-starter.GPUI-Starter/runtime/forwarded-deep-links.queue`
- **Linux:** `$XDG_CACHE_HOME/gpuistarter/runtime/forwarded-deep-links.queue`، أو `~/.cache/gpuistarter/runtime/forwarded-deep-links.queue` عندما يكون `XDG_CACHE_HOME` غير معيّن أو غير مطلق
- **Windows:** دليل ذاكرة التخزين المؤقت الخاص بالمستخدم

عندما لا يكون للتطبيق دليل تخزين مؤقت، تعيد `queue_file_path()` القيمة `None` ويُعطَّل الخيار الاحتياطي لقائمة الانتظار. ويستمر مقبس IPC في العمل.

## معالجة أحداث الروابط العميقة

تُصدر النسخة الأساسية الحدث `AppEventKind::DeepLinkReceived(String)` في قائمة انتظار أحداث التطبيق. يتعامل جذر التطبيق معه في `handle_deep_link` (`src/shell/root/app_root/state.rs`). تجرّب هذه الدالة روابط استدعاء المصادقة أولاً عندما تكون ميزة `auth-core` مفعّلة. ثم تستدعي `AppRoute::parse_deep_link` (`src/shell/route.rs`) التي تضبط المسار أو تُصدر خطأً.

تتحقق الوحدة فقط من البادئة `gpui-starter://`. التحليل هو مهمة المعالج. في القالب، يحدّد المضيف (host) اسم صفحة، مثل `gpui-starter://settings`. أي مضيف لا يطابق صفحة يعد خطأً.

## الإيقاف

تعمل `shutdown(cx)` من معالج الخروج في `src/app/init.rs`. تمسح الراية `ipc_running` وترسل السطر `__shutdown__` لإيقاظ حلقة القبول لدى المستمع:

```rust
pub fn shutdown(cx: &mut App) {
    if let Some(runtime) = cx.try_global::<SingleInstanceRuntime>() {
        runtime.ipc_running.store(false, Ordering::SeqCst);
        if let Some(ipc_name) = &runtime.ipc_name {
            let _ = send_forwarded_link_via_ipc(ipc_name, "__shutdown__");
        }
    }
}
```

عندما يكون المقبس ملفًا، فإن إسقاط `SingleInstanceRuntime` يزيله أيضًا.

## الإعدادات

| الإعداد | الافتراضي | الغرض |
|---------|-----------|-------|
| `INSTANCE_NAME` في `single_instance.rs` | `com.gpui-starter.app.instance` | اسم القفل. |
| `APP_URL_SCHEME` في `src/foundation/identity.rs` | `gpui-starter` | بادئة المخطط لاكتشاف الروابط العميقة وتحليل المسارات والتسجيل على Windows. |
| اسم مقبس IPC في `ipc_name()` | `com.gpui-starter.app.forwarder` | اسم المقبس على Linux وWindows. |
| فترة فحص قائمة الانتظار في `start_forwarded_link_poller()` | 450 ms | معدل تفريغ النسخة الأساسية لملف قائمة الانتظار. |
| متغير البيئة `GPUI_STARTER_SINGLE_INSTANCE_DIR` | غير معيّن | يضع القفل والمقبس وملف قائمة الانتظار تحت هذا الدليل. |

لاستخدام مخطط آخر، مثل `myapp://`:

- غيّر قيمة `APP_URL_SCHEME`.
- على macOS، لا يتعامل القالب مع الروابط التي يفتحها النظام. أضف `CFBundleURLTypes` بمخططك إلى ملف `Info.plist` الذي ينشئه `scripts/create-release-app.sh`. يسلّم macOS عنوان URL كحدث لا كوسيط سطر أوامر، لذا سجّل أيضًا رد النداء `on_open_urls` الخاص بـ GPUI على التطبيق وأصدر `DeepLinkReceived` منه.
- على Linux، غيّر `MimeType=x-scheme-handler/gpui-starter` في `resources/com.gpui-starter.app.desktop` و`scripts/gen-pkgbuild.sh`.
- على Windows، يُسجَّل المخطط عند بدء التشغيل كمعالج خاص بالمستخدم للملف التنفيذي قيد التشغيل. يحدث ذلك فقط في الإصدارات التي تتضمن ميزة `platform-pack`، والتي تشملها `full` ولا تشملها `standard`.

## الإبلاغ عن القدرات

تضبط الوحدة قدرتين في نظام التشخيص:

- `single_instance`: تُضبط عند الحصول على القفل. لا تُضبط عند فشل نظام القفل الفرعي.
- `second_instance_forwarding`: تُضبط إلى متدهورة (degraded) عندما لا يمكن بدء مستمع IPC. تعتمد الروابط المعاد توجيهها حينئذٍ على ملف قائمة الانتظار، الذي لا يوجد إلا عندما يكون للتطبيق دليل تخزين مؤقت.

يمكن قراءتهما من صفحة Diagnostics أو عبر `crate::capabilities`.

## تعطيل الحاجز

لتشغيل نسخة ثانية معزولة على macOS أو Linux، شغّلها مع تعيين `GPUI_STARTER_SINGLE_INSTANCE_DIR` إلى دليل خاص بها. عندها يكون القفل والمقبس منفصلين:

```bash
GPUI_STARTER_SINGLE_INSTANCE_DIR=/tmp/gpui-second cargo run
```

لإزالة الحاجز نهائيًا، احذف الفحص المسبق من `bootstrap()` في `src/web.rs`:

```rust
pub fn bootstrap() {
    let app_runtime = gpui_kit::application().with_assets(crate::platform::assets::CombinedAssets::new());
    app_runtime.run(move |cx| {
        app::init(cx);
        cx.activate(true);
        app::create_new_window("My App", cx);
    });
}
```

تغيير `INSTANCE_NAME` يمنح النسخة الثانية قفلها الخاص فقط، لكن النسختين تظلان تستخدمان مقبس IPC نفسه. أثناء تشغيل النسخة الأولى، لا تستطيع الثانية الارتباط بذلك المقبس، وتُعد قدرتها `second_instance_forwarding` متدهورة.

## انظر أيضًا

- [البدء](/ar/docs/getting-started/): إعداد المشروع وخطوات البناء
- [الهندسة المعمارية](/ar/docs/architecture/): كيف تترابط الوحدات عبر التطبيق
- [التوجيه والتنقل](/ar/docs/routing/): كيف تُعالَج مسارات الروابط العميقة
- [تطبيقات النسخة الواحدة في Rust](/blog/single-instance-rust-app/): شرح تعليمي للنمط
