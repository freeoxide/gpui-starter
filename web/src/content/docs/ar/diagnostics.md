---
title: "صفحة التشخيص: فحص حالة تطبيق GPUI"
label: التشخيص
description: "تعرض صفحة التشخيص في gpui-starter حالة التخزين والاتصال والمصادقة وتقارير الأعطال والقدرات، وتنسخ ملخصاً لتقارير الأخطاء."
---

تعرض صفحة التشخيص (`src/features/pages/diagnostics/mod.rs`) صفوف مفتاح/قيمة مقروءة من لقطات (snapshots) الأنظمة الفرعية. كما توفر أزراراً لإجراءات الاستعادة. يغيّر زرا إعادة ضبط التشغيل الأول وإعادة رفع الأعطال حالة التطبيق، لذا فليست الصفحة للقراءة فقط.

استخدمها لمعاينة حالة التطبيق بالكامل في مكان واحد عند تصحيح مشكلة أو كتابة بلاغ خطأ.

للاطلاع على البنية المعمارية خلفها، راجع [البنية المعمارية](/ar/docs/architecture/). ولسير عمل التصحيح، راجع [Rust desktop debugging techniques](/blog/rust-desktop-debugging-techniques/).

## موقع الوحدة

الصفحة هي عرض GPUI في `src/features/pages/diagnostics/`. يحتوي `mod.rs` على العرض وأزراره، ويبني `rows.rs` الصفوف.

تحتاج الصفحة إلى ميزة `diagnostics`. وهي موجودة في مجموعتي `standard` الافتراضية و`full`، وغير موجودة في `minimal`. في مجموعة ميزات مخصصة، فعّل أيضاً `auth-core` و`notifications` و`storage-sqlite` التي يدرجها `modules.toml` كمتطلبات. المسار هو `gpui-starter://diagnostics`. راجع [التوجيه](/ar/docs/routing/).

## ما تعرضه الصفحة

يقرأ `rows::build_diagnostic_rows` لقطة واحدة لكل نظام فرعي:

| الفئة | المصدر | أمثلة الصفوف |
|----------|--------|--------------|
| بيانات التطبيق الوصفية | متغيرات بيئة وقت الترجمة | اسم التطبيق، الإصدار |
| دورة الحياة | `LifecycleState` | المرحلة (Starting/Running/ShuttingDown/Crashed)، خطوة بدء التشغيل، خطوة الإغلاق، خطأ بدء التشغيل، ملخص الـ panic |
| الإشعارات | `notifications::snapshot()` | الخلفية النشطة، حالة الإذن، سبب التدهور |
| الاتصال | `connectivity::snapshot()` | الحالة، رابط الفحص، آخر خطأ |
| التخزين الآمن | `secure_storage::snapshot()` | التوفر، آخر خطأ |
| الجلسة والمصادقة | `session::snapshot()`, `auth_ui::snapshot()` | حالة الجلسة، حالة المصادقة، المزوّد، انتهاء صلاحية الرمز، خلفية التخزين، انتظار التشغيل الأول |
| الأوامر | `commands::REGISTRY` | العدد، العناوين، حالة التفعيل وسبب التعطيل لكل أمر |
| السجلات | `logging::snapshot()` | التفعيل، نشاط الحارس، آخر خطأ |
| التخزين | `storage::snapshot()` | التوفر، السلامة، مسار قاعدة البيانات، إصدار المخطط، آخر صيانة، آخر ترحيل، الخطأ |
| القياس عن بُعد | `telemetry::snapshot()` | التضمين عند الترجمة، الموافقة، التفعيل، الوضع، نقطة النهاية، الخطأ، الأحداث المسجّلة |
| إمكانية الوصول | `accessibility::snapshot()` | ربط AccessKit، تفعيل الجسر، الحالة |
| إجراءات سطح المكتب | `desktop_actions::snapshot()` | توفر الحافظة والمنتقي والفاتح، المراقبون النشطون، آخر خطأ |
| التراجع/الإعادة | `undo_stack::snapshot()` | أحجام المكدّسات، آخر تسمية، آخر طابع زمني، آخر رفض |
| الاختصارات | `shortcuts::snapshot()` | التفعيل، المسجّلة، الاختصار، الخطأ |
| سطح الأخطاء | `error_surface::latest()`, `record_count()` | العدد، أحدث رسالة |
| تقارير الأعطال | `crash_report::snapshot()` | العدد المعلّق، آخر طابع زمني، نقطة نهاية الرفع، آخر خطأ رفع |
| مسارات التطبيق | `app_state` (فقط عند تحميل الإعدادات) | مجلدات الإعدادات والبيانات والذاكرة المؤقتة والسجلات، بادئة ملف السجل، ملف الحالة، المسار النشط، إصدار الإعدادات، أخطاء التحميل والحفظ |
| القدرات | `capabilities::snapshot()` | صف واحد لكل قدرة مسجّلة |

### صفوف القدرات

يسجّل كل نظام فرعي حالته باستخدام `capabilities::set()` عند بدء التشغيل. تعرض الصفحة صفاً واحداً لكل مدخل:

```text
Capability:native_notifications: supported=true enabled=true degraded=false reason=- error=-
```

يعرض `reason` و`error` الرمز `-` عند عدم ضبطهما. راجع [البنية المعمارية](/ar/docs/architecture/) لنظام القدرات.

## أزرار الإجراءات

| الزر | السلوك |
|--------|----------|
| Refresh | يدفع `DiagnosticsChanged` إلى طابور أحداث التطبيق. معالج جذر التطبيق لهذا الحدث لا يفعل شيئاً، لذا لا يعيد الزر قراءة اللقطات. |
| Reset First-Run | يضبط `first_run_completed` إلى `false` في إعدادات التطبيق. |
| Copy Diagnostics | يستدعي `desktop_actions::copy_diagnostics(cx)`. عند الفشل، يبلّغ سطح الأخطاء. |
| Open Logs Folder | يستدعي `desktop_actions::open_logs_folder(cx)` لفتح مجلد السجلات في مدير ملفات النظام. عند الفشل، يبلّغ سطح الأخطاء. |
| Dismiss Latest Error | يغلق أحدث مدخل من `error_surface::latest()`. |
| Retry Crash Upload | يستدعي `crash_report::upload_pending_reports(cx)`. |

يظهر زر سابع باسم Trigger Test Panic فقط في بنيات التصحيح (`cfg!(debug_assertions)`). يطلق panic عمداً لاختبار إنشاء تقارير الأعطال من البداية للنهاية.

## كيف تعمل

### إعادة العرض

يشترك `DiagnosticsPage::new` في 13 كائناً عاماً عبر الدالة المساعدة `track` في `mod.rs`:

```rust
fn track<T: Global>(window: &mut Window, cx: &mut Context<DiagnosticsPage>) -> Subscription {
    cx.observe_global_in::<T>(window, |_, _, cx| cx.notify())
}
```

أي تغيير في أحد هذه الكائنات العامة يعيد عرض الصفحة. حالة الجلسة والاتصال والسجلات والأوامر ليست ضمنها، لذا تتحدّث صفوفها عند إعادة العرض التالية فقط. تبقى الاشتراكات في `_subscriptions`، ويؤدي إسقاط الصفحة إلى إسقاطها.

### التصدير إلى الحافظة

يستدعي `desktop_actions::copy_diagnostics(cx)` الدالة `build_diagnostics_text` في `src/services/desktop_actions.rs`. تعيد سطراً واحداً جاهزاً للصق في بلاغ خطأ:

```rust
fn build_diagnostics_text(cx: &App) -> String {
    let app_state = crate::app_state::config(cx);
    let stage = cx
        .try_global::<crate::lifecycle::LifecycleState>()
        .map(|s| s.stage)
        .unwrap_or(crate::lifecycle::LifecycleStage::Starting);
    let connectivity = crate::connectivity::snapshot(cx);
    format!(
        "app={} version={} route={} lifecycle={:?} connectivity={:?}",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        app_state.active_route.to_url(),
        stage,
        connectivity.state
    )
}
```

## الوصول إلى الصفحة

افتح `gpui-starter://diagnostics`، أو اختر Diagnostics من الشريط الجانبي، أو ابحث عن "Diagnostics" في [مشغّل الأوامر](/ar/docs/command-launcher/) (`Cmd+K` على macOS، و`Ctrl+K` على Linux وWindows).

تعمل هذه الأوامر من مشغّل الأوامر دون فتح الصفحة:

| الأمر | التأثير |
|---------|--------|
| Copy Diagnostics | تصدير إلى الحافظة من أي سياق |
| Open Logs Folder | إظهار السجلات في مدير ملفات النظام |
| Open Config Folder | إظهار مجلد الإعدادات في مدير ملفات النظام |

## إضافة صفوف مخصصة

1. أنشئ بنية لقطة لنظامك الفرعي وثبّتها ككائن عام في GPUI، وأضف دالة `snapshot(cx: &App)` تقرؤها.
2. في `DiagnosticsPage::new` داخل `mod.rs`، أضف `track::<MySnapshot>(window, cx)` إلى `vec![]`.
3. في `build_diagnostic_rows` داخل `rows.rs`، أضف صفاً يستخدم مفتاح ترجمة كتسمية له:

```rust
let my = my_subsystem::snapshot(cx);
rows.push(row("diagnostics_my_status", &my.status));
```

ثم أضف `diagnostics_my_status` إلى `locales/en.yml` و`locales/zh-CN.yml`. تترجم `row()` المفتاح قبل عرض التسمية.

## توسيع تصدير الحافظة

عدّل `build_diagnostics_text` في `src/services/desktop_actions.rs` لإضافة حقول جديدة. أبقِ المخرجات في سطر واحد، بينما تبقى مجموعة الصفوف الكاملة على الصفحة.

## مستندات ذات صلة

- [البنية المعمارية](/ar/docs/architecture/): كيف تتكامل الكائنات العامة والقدرات وناقل الأحداث
- [الإشعارات](/ar/docs/notifications/): حالة الإشعارات المعروضة هنا
- [التخزين الآمن](/ar/docs/secure-storage/): صف تخزين بيانات الاعتماد
- [التوجيه](/ar/docs/routing/): كيف ترتبط الصفحات بالروابط
- [الاختبارات](/ar/docs/testing/): تثبيت وإزالة الكائنات العامة في اختبارات الصفحات

## مقالات ذات صلة

- [Rust desktop debugging techniques](/blog/rust-desktop-debugging-techniques/)
- [Rust desktop crash reporting](/blog/rust-desktop-crash-reporting/)
- [Rust desktop error boundaries](/blog/rust-desktop-error-boundaries/)
