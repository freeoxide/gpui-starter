---
title: "الإبلاغ عن الأعطال لتطبيقات سطح المكتب بلغة Rust مع GPUI"
label: الإبلاغ عن الأعطال
description: "كيف يكتب gpui-starter تقرير JSON لكل panic في Rust، ويخزنه في SQLite، ويرفعه إلى نقطة النهاية عند التشغيل التالي للتطبيق."
---

يطبع panic في Rust تتبّع المكدّس إلى stderr ثم ينهي العملية. تضيع هذه المخرجات بمجرد إغلاق الطرفية. يكتب نظام الإبلاغ عن الأعطال في gpui-starter تقرير JSON لكل panic، ويخزنه في SQLite، ويرفعه إلى نقطة نهاية تضبطها. تُرفع تقارير العطل عند التشغيل التالي.

للاطلاع على ترتيب بدء التشغيل والإغلاق، راجع [البنية المعمارية](/ar/docs/architecture/).

## كيف يعمل

1. **خطّاف Panic.** يُثبّت عند بدء التشغيل. يكتب التقرير على القرص ثم يستدعي الخطّاف السابق.
2. **علامة العطل.** ملف يُكتب عند بدء التشغيل ويُحذف عند الخروج. إذا ظل موجوداً عند التشغيل التالي، فهذا يعني أن التشغيل السابق لم يُغلق بشكل طبيعي.
3. **مسار الرفع.** بعد حدوث عطل، ينقل التقارير المعلّقة من القرص إلى SQLite ويرسلها بطلبات POST إلى نقطة النهاية.

## بنية الوحدة

```tree
src/services/crash_report.rs                # CrashReport model, file I/O, upload logic
src/services/storage/backend.rs             # SQLite reads and writes for crash reports
src/persistence/sqlite/db_migrations.rs     # crash_reports table (migration 3)
src/app/init.rs                             # Startup and shutdown wiring
src/services/lifecycle.rs                   # Panic hook, crash marker, render-path tracking
src/features/pages/diagnostics/mod.rs       # Diagnostics page (crash report status)
src/features/pages/error_playground/mod.rs  # Page with a background panic button
```

## نموذج البيانات CrashReport

ينتج كل panic كائناً من نوع `CrashReport`:

```rust
pub struct CrashReport {
    pub id: String,                 // crash-<nanos in hex>-<pid>-<sequence>
    pub panic_message: String,      // Panic info string, at most 2048 characters
    pub backtrace: String,          // At most 8192 characters
    pub app_version: String,        // CARGO_PKG_VERSION at compile time
    pub os: String,                 // std::env::consts::OS
    pub arch: String,               // std::env::consts::ARCH
    pub timestamp: String,          // RFC 3339, UTC
    pub render_path: bool,          // Whether the render guard was active (see Error boundary)
    pub recent_errors: Vec<String>, // Up to 20 messages, each at most 512 characters
}
```

تُستبدل المسارات الواقعة تحت المجلد الرئيسي بالرمز `~` في رسالة الـ panic، وفي تتبّع المكدّس، وفي الأخطاء الأخيرة.

تُملأ `recent_errors` عبر `lifecycle::track_recent_error`، والتي تستدعيها شيفرة عرض الأخطاء وإعادة التحميل وإعادة التشغيل.

## خطّاف Panic

يثبّت `app::init` في `src/app/init.rs` الخطّاف مبكراً أثناء بدء التشغيل، قبل كتابة علامة العطل. يلتف الخطّاف حول الخطّاف السابق ثم:

- يخزّن ملخص الـ panic لحدّ الخطأ (error boundary).
- يضبط راية panic العرض إذا كان حارس العرض (render guard) نشطاً.
- يكتب التقرير إلى `{data_dir}/crash_reports/{id}.json` باستخدام `std::fs`. يستخدم الخطّاف `std` والحالة الساكنة فقط، لأن GPUI أو tracing قد يكونان في منتصف استعارة (borrow) عند وقوع panic. أي panic داخل الخطّاف لا يكتب شيئاً.

لا تكتب حالات الـ panic التي تقع قبل تشغيل `set_app_data_dir` أي ملف. يُنفَّذ هذا الاستدعاء بعد تهيئة `app_state`.

يُلتقط تتبّع المكدّس دائماً، ولا يلزم ضبط `RUST_BACKTRACE`.

## علامة العطل

العلامة هي ملف باسم `crash-marker` داخل مجلد بيانات التطبيق، ولا تُكتب في المجلد المؤقت. على أنظمة Unix تُنشأ بصلاحيات `0600`.

```ini
pid=12345
started_at=2026-06-05T14:30:00.000000000+00:00
```

عند بدء التشغيل، يقرأ `check_previous_crash` العلامة القديمة ويسجّلها، ثم يستبدلها `write_crash_marker`. يحذف الإغلاق الطبيعي العلامة. إذا قُتلت العملية أو خرجت دون إغلاق طبيعي، تبقى العلامة ويكتشفها التشغيل التالي.

## الحفظ القائم على الملفات

تُكتب التقارير بصيغة JSON إلى `{data_dir}/crash_reports/`. عند التشغيل التالي، تقرأ البنيات التي تتضمن ميزة `storage-sqlite` هذا المجلد، وترتّب التقارير من الأحدث إلى الأقدم، وتحفظ كل واحد في SQLite. لا يُحذف الملف إلا بعد حفظ صفّه. أما الملفات التي يفشل تحليلها فتُسجّل وتُحفظ كما هي.

## الحفظ في SQLite

ينشئ الترحيل رقم 3 جدول `crash_reports`. تكون قيمة العمود `uploaded` هي `0` إلى أن ينجح الرفع.

```sql
CREATE TABLE IF NOT EXISTS crash_reports (
    id TEXT PRIMARY KEY,
    panic_message TEXT NOT NULL,
    backtrace TEXT NOT NULL,
    app_version TEXT NOT NULL,
    os TEXT NOT NULL,
    arch TEXT NOT NULL,
    timestamp TEXT NOT NULL,
    render_path BOOLEAN NOT NULL DEFAULT 0,
    recent_errors TEXT NOT NULL DEFAULT "[]",  -- JSON array
    uploaded BOOLEAN NOT NULL DEFAULT 0,
    uploaded_at TEXT,
    upload_error TEXT                          -- not written by the current code
);

CREATE INDEX IF NOT EXISTS idx_crash_reports_timestamp ON crash_reports (timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_crash_reports_uploaded ON crash_reports (uploaded);
```

تحذف صيانة التخزين التقرير بعد 30 يوماً من رفعه (`CRASH_REPORT_RETENTION_DAYS` في `src/services/storage/backend.rs`).

## مسار الرفع

تُقرأ نقطة النهاية من متغير بيئة وقت الترجمة، وتُدمج في الملف الثنائي. إذا لم يكن المتغير مضبوطاً، يُعطَّل الرفع.

```bash
GPUI_CRASH_REPORT_URL=https://api.example.com/crash-reports cargo build --release
```

تنفّذ دورة الرفع الخطوات التالية:

1. تنقل الملفات المعلّقة إلى SQLite، ثم تحمّل حتى 50 صفاً بقيمة `uploaded = 0` من الأحدث إلى الأقدم. تنتظر الصفوف بعد 50 دورة لاحقة.
2. ترسل كل تقرير بطلب POST بصيغة JSON مع الترويسة `Content-Type: application/json`، واحداً تلو الآخر.
3. عند استجابة 2xx، تضبط `uploaded = 1` و`uploaded_at`. أي حالة أخرى أو خطأ نقل يترك الصف معلّقاً ويضبط `last_upload_error`.
4. تحدّث الكائن العام `CrashReportSnapshot`. لا تتجاوز `pending_count` القيمة 50، وهي حجم الدفعة الواحدة.

تبدأ دورة الرفع عند التشغيل التالي بعد عطل، أو عبر **Retry Crash Upload** في صفحة التشخيص، أو من `crash_report::upload_pending_reports(cx)`، وعند الخروج. لا تفعل الدورة شيئاً إذا كانت نقطة النهاية فارغة أو إذا كانت هناك دورة أخرى قيد التنفيذ. عند غياب نقطة النهاية، تبقى التقارير في SQLite.

```rust
pub struct CrashReportSnapshot {
    pub pending_count: usize,
    pub last_crash_timestamp: Option<String>,
    pub upload_endpoint: String,
    pub last_upload_error: Option<String>,
    pub upload_in_progress: bool,
}
```

يمكن قراءته من أي سياق GPUI:

```rust
let snap = crash_report::snapshot(cx);
println!("pending: {}, last crash: {:?}", snap.pending_count, snap.last_crash_timestamp);
```

## حدّ الخطأ (Error boundary)

ينهي panic أثناء العرض العملية، ولا يلتقطه القالب. ما يبقى هو التقرير المكتوب على القرص.

تكون `render_path` بقيمة `true` فقط أثناء نشاط `enter_render_path()`، وهو ما يغطي استدعاء `active_page_view` في `src/shell/root/app_root/render.rs`. يستدعي GPUI دالة `render` الخاصة بالصفحة لاحقاً أثناء التخطيط (layout)، لذا يُسجَّل أي panic هناك بقيمة `render_path: false`. للاطلاع على الصفحة الاحتياطية، راجع [حدود الأخطاء](/ar/docs/error-boundaries/).

## الإعدادات

| الخيار | النوع | الافتراضي | الوصف |
|--------|------|---------|-------------|
| `GPUI_CRASH_REPORT_URL` | متغير بيئة وقت الترجمة | `""` | نقطة نهاية الرفع. القيمة الفارغة تعطّل الرفع. |
| `data_dir` | مسار وقت التشغيل | من `app_state::paths` | يحتوي على `crash_reports/` و`crash-marker`. |
| `recent_errors` | مخزن حلقي في الذاكرة | 20 عنصراً | رسائل الأخطاء المرفقة بالتقارير. |

يتطلب الحفظ والرفع ميزة `storage-sqlite`، وهي مفعّلة افتراضياً ضمن مجموعة `standard`. البنيات التي تستبعدها، مثل `--no-default-features`، تستمر في كتابة ملفات التقارير وعلامة العطل، لكن لا يوجد ما يقرأها أو يرفعها. لا تحتوي بنيات Wasm على علامة عطل ولا ترفع التقارير.

## التهيئة والإغلاق

عند بدء التشغيل، يثبّت `src/app/init.rs` خطّاف panic، ويضبط مجلد البيانات، ويتحقق من العلامة السابقة، ويكتب علامة جديدة. ثم يضبط `crash_report::initialize` الكائن العام `CrashReportSnapshot`. يبدأ الاستيراد والرفع بمجرد توفر بيئة تشغيل التخزين، ولا يُنفَّذ الرفع إلا إذا كان التشغيل السابق قد تعطّل.

عند الخروج، يبدأ `crash_report::shutdown` رفعاً أخيراً وينتظر حتى 5 ثوانٍ لأي رفع قيد التنفيذ. تُحذف علامة العطل أثناء الخروج.

## صفحة التشخيص

تقرأ صفحة [التشخيص](/ar/docs/diagnostics/) الكائن `CrashReportSnapshot` وتعرض العدد المعلّق، والطابع الزمني لآخر عطل، ونقطة نهاية الرفع، وآخر خطأ رفع. يبدأ زر **Retry Crash Upload** دورة رفع. ويطلق زر **Trigger Test Panic** حالة panic تجريبية، ويظهر فقط في بنيات التصحيح (debug).

## موضوعات ذات صلة

- [البنية المعمارية](/ar/docs/architecture/): بنية التطبيق وترتيب بدء التشغيل
- [التشخيص](/ar/docs/diagnostics/)
- [حدود الأخطاء](/ar/docs/error-boundaries/)
- [الاختبارات](/ar/docs/testing/)
- [الإشعارات](/ar/docs/notifications/)
- [Crash reporting in Rust desktop apps](/blog/rust-desktop-crash-reporting/)
- [Rust desktop debugging techniques](/blog/rust-desktop-debugging-techniques/)
- [Rust desktop error boundaries](/blog/rust-desktop-error-boundaries/)
