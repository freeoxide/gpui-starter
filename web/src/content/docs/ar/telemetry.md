---
title: "القياس عن بُعد الاختياري لتطبيقات سطح المكتب بلغة Rust (OTLP)"
label: القياس عن بُعد
description: "كيف يتعامل gpui-starter مع القياس عن بُعد: معطّل افتراضياً، تسجيل محلي، مصدّر OTLP خلف راية ميزة، الموافقة، ولماذا لا تُصدَّر الأحداث بعد."
---

يقع نظام القياس عن بُعد (Telemetry) في `src/services/telemetry/mod.rs`، وتقع المصبّات (sinks) في `sink.rs`. استورده باستخدام `use crate::telemetry;`. يبدأ معطّلاً. لا يُفعَّل أي وضع إلا عند استدعاء `set_mode` مع ضبط `consented` على `true`.

## كيف يعمل

يستخدم القياس عن بُعد السمة `TelemetrySink` بثلاثة تطبيقات:

| المصب | الوضع | ما يحدث |
|------|------|-------------|
| `DisabledSink` | `Disabled`، أو أي وضع مع `consented` مضبوطاً على `false` | يعيد كل استدعاء `Ok(())`. لا يُسجَّل شيء ولا يُصدَّر. |
| `LocalSink` | `LocalOnly` | تُسجَّل الأحداث بمستوى `debug` والأخطاء بمستوى `warn` عبر `tracing`. دون أي اتصالات شبكة. |
| `RemoteSink` | `Remote` | تُسجَّل الاستدعاءات عبر `tracing`. تُصدَّر التتبّعات عبر OTLP فقط مع ميزة `otlp`. راجع الوضع البعيد أدناه. |

يبدّل `set_mode` المصب في كل مرة يُستدعى فيها دون الحاجة لإعادة التشغيل.

## أوضاع القياس عن بُعد

```rust
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TelemetryMode {
    #[default]
    Disabled,
    LocalOnly,
    Remote,
}
```

**Disabled** هو الوضع الافتراضي. تنجح الاستدعاءات ولا تسجّل شيئاً، لكن العداد `events_recorded` يستمر في الزيادة.

**LocalOnly** يكتب الأحداث والأخطاء إلى مشترك `tracing`. يكتب المشترك إلى stdout وإلى ملف يومي باسم `gpui-starter.log` داخل مجلد سجلات التطبيق. يقرأ المرشّح `RUST_LOG` ويضيف الإعدادات الافتراضية من `src/services/logging.rs`، والتي تفعّل `gpui_starter=trace`.

**Remote** يصدّر التتبّعات عبر HTTP/Protobuf، وفقط في البنيات التي تتضمن ميزة `otlp`:

- يرسل المصدّر الطلبات إلى `{endpoint}/v1/traces`. نقطة النهاية هي عنوان أساسي (base URL).
- يحتاج المصدّر إلى بيئة تشغيل Tokio الخاصة بالتطبيق، وبدونها لا يُثبَّت.
- بدون ميزة `otlp`، لا يُثبَّت أي مصدّر. ومع وجود الموافقة، يضبط `set_mode` الحقل `last_error`، ويفشل كل استدعاء تسجيل دون احتسابه.
- لا تنشئ استدعاءات التسجيل مقاطع تتبّع (spans). تكتب فقط أسطر `tracing`، لذا لا يرسل `record_event` و`record_error` بيانات أحداث إلى المجمّع (collector).

## التهيئة

استدعِ `telemetry::initialize(cx)` عند بدء التشغيل، قبل أي شيفرة تسجّل أحداثاً. ينفّذ `src/app/init.rs` ذلك.

يثبّت `initialize` الكائنين العامين `TelemetrySnapshot` و`TelemetryRuntime`، ثم يقرأ `telemetry_mode` من إعدادات التطبيق. إذا لم يكن الوضع المحفوظ `Disabled`، يستدعي `set_mode` مع ضبط `consented` على `true`. لا تُحفظ الموافقة، لذا يُعاد تفعيل الوضع المحفوظ غير المعطّل في كل تشغيل دون سؤال المستخدم مجدداً.

## ضبط الوضع

```rust
use crate::telemetry::{self, TelemetryMode};

// User consented and picked local-only logging
telemetry::set_mode(TelemetryMode::LocalOnly, true, None, cx);

// User wants remote export to a custom collector
telemetry::set_mode(
    TelemetryMode::Remote,
    true,
    Some("https://telemetry.example.com:4318"),
    cx,
);

// User opted out
telemetry::set_mode(TelemetryMode::Disabled, false, None, cx);
```

يُستخدم الوسيط `endpoint` فقط في وضع `Remote`. مرّر `None` لاستخدام ترتيب الحل الموضح في [تحديد نقطة النهاية](#تحديد-نقطة-النهاية). لا يُحفظ هذا الوسيط. بعد إعادة التشغيل، يستخدم وضع `Remote` المحفوظ متغير البيئة أو نقطة النهاية الافتراضية.

لا يحفظ `set_mode` الوضع إلا عندما تكون `consented` مضبوطة على `true`. ودون موافقة يحفظ `Disabled`، ليبدأ التشغيل التالي والقياس عن بُعد معطّل.

## تسجيل الأحداث والأخطاء

```rust
telemetry::record_event("settings_test_event", cx);
telemetry::record_error("settings_test_error", cx);
telemetry::set_user_property("segment", "beta", cx);
```

يزيد الاستدعاء الناجح قيمة `events_recorded` ويمسح `last_error`. يضبط الاستدعاء الفاشل `last_error` ولا يزيد العداد.

## التفريغ والإغلاق

```rust
telemetry::flush(cx);     // safe to call repeatedly
telemetry::shutdown(cx);  // call once, at app exit
```

- يعمل `flush` على منفّذ الخلفية ويعود قبل انتهاء التصدير. تُكتب نتيجته في `last_error`.
- مع ميزة `otlp`، يستدعي `flush` الدالة `force_flush` على مزوّد التتبّع، الذي يواصل العمل. وبدون مزوّد، ينجح `flush` في وضعي `Disabled` و`LocalOnly`. وفي وضع `Remote` يفشل ويضبط `last_error`.
- يفرّغ `shutdown` البيانات ثم يغلق مزوّد التتبّع العام لـ OpenTelemetry. يستدعيه التطبيق من `src/app/init.rs` عند الإغلاق.

## قراءة حالة القياس عن بُعد

يعيد `telemetry::snapshot(cx)` نسخة مستنسخة من الكائن العام `TelemetrySnapshot`، أو القيم الافتراضية إذا لم يكن الكائن مضبوطاً.

### حقول TelemetrySnapshot

| الحقل | النوع | الوصف |
|-------|------|-------------|
| `compiled` | `bool` | `true` عند البناء بميزة `otlp`. لا تفعّلها `standard` ولا `full`. |
| `consented` | `bool` | يضبطه `set_mode`. وتضبطه استعادة بدء التشغيل إلى `true` عند حفظ وضع غير معطّل. |
| `enabled` | `bool` | `consented && mode != Disabled`. حالة التشغيل الفعلية. |
| `mode` | `TelemetryMode` | الوضع الحالي. |
| `endpoint_redacted` | `Option<String>` | المضيف والمنفذ، مع استبدال المسار بـ `/…` (مثال: `telemetry.example.com:4318/…`). يكون `None` حتى يعمل `set_mode`. يُملأ في كل الأوضاع بما فيها `Disabled`. |
| `events_recorded` | `u64` | عدد استدعاءات التسجيل التي أعادت `Ok`. لا يُصفَّر عند تغيير الوضع، ويشمل الاستدعاءات أثناء التعطيل. |
| `last_error` | `Option<String>` | آخر فشل من تثبيت المصدّر في `set_mode` أو استدعاء تسجيل أو تفريغ. يُمسح عند نجاح الاستدعاء أو التفريغ أو `set_mode` التالي. |

## تحديد نقطة النهاية

يحدد `set_mode` نقطة النهاية بهذا الترتيب، مع تجاهل القيم الفارغة:

1. الوسيط `endpoint`.
2. متغير البيئة `OTEL_EXPORTER_OTLP_ENDPOINT`. يُقرأ في كل استدعاء لـ `set_mode`.
3. `http://localhost:4318`.

```rust
// Explicit endpoint
telemetry::set_mode(TelemetryMode::Remote, true, Some("https://my-collector:4318"), cx);

// Let the env var or default decide
telemetry::set_mode(TelemetryMode::Remote, true, None, cx);
```

نقطة النهاية هي عنوان أساسي، ويضيف المصدّر اللاحقة `/v1/traces`.

## ميزة Cargo: `otlp`

يعرّف ملف `Cargo.toml` الجذري هذه الميزة:

```toml
[features]
otlp = ["dep:opentelemetry-otlp", "dep:opentelemetry_sdk"]
```

تكون `otlp` معطّلة افتراضياً وليست جزءاً من `standard` أو `full`. تفعّل `opentelemetry-otlp` (مع `http-proto` و`reqwest-client`) و`opentelemetry_sdk` (مع `rt-tokio` و`trace`). وتُضبط الإصدارات في `Cargo.toml`.

```bash
cargo build --features otlp
```

## التكامل مع نظام القدرات

يحدّث كل استدعاء لـ `set_mode` أو التسجيل أو التفريغ قدرة `telemetry` (`Capability::TELEMETRY`) في السجل العام للتطبيق:

- `supported` يساوي `compiled`.
- `enabled` يساوي `enabled`.
- `degraded` يساوي `true` عند ضبط `last_error`.
- `reason` يساوي `telemetry disabled until consent` عندما تكون `consented` تساوي `false`.
- يُنسخ `last_error` من اللقطة.

تعرض صفحة التشخيص هذه الحالة. راجع [التشخيص](/ar/docs/diagnostics/).

## مصبّات مخصصة

للسمة `TelemetrySink` أربع دوال:

```rust
pub trait TelemetrySink: Send + Sync {
    fn record_event(&self, name: &str) -> Result<(), TelemetryError>;
    fn record_error(&self, error: &str) -> Result<(), TelemetryError>;
    fn set_user_properties(&self, key: &str, value: &str) -> Result<(), TelemetryError>;
    fn flush(&self) -> Result<(), TelemetryError>;
}
```

لا توجد واجهة تسجيل برمجية. يختار `set_mode` المصب عبر مطابقة `(mode, consented)`. لإضافة مصب جديد، أضف متغيراً في `TelemetryMode` وفرع مطابقة في `set_mode` داخل `src/services/telemetry/mod.rs`.

## الاختبارات

يغطي `src/services/telemetry.test.rs` تحديد نقطة النهاية، وإخفاء جزء من نقطة النهاية، و`RemoteSink` مع ميزة `otlp` وبدونها. يحتوي `FakeSink` فيه على رايتي `fail_record` و`fail_flush` لافتعال الأخطاء. تثبّت الاختبارات مصباً عبر ضبط الكائن العام `TelemetryRuntime` ثم تفحص `snapshot(cx)` والقدرة. راجع [الاختبارات](/ar/docs/testing/) لإطار اختبار GPUI.

## مستندات ذات صلة

- [البنية المعمارية](/ar/docs/architecture/): أنماط كيانات GPUI والعمل غير المتزامن.
- [الاختبارات](/ar/docs/testing/): إطار اختبار GPUI و`TestAppContext`.
- [التشخيص](/ar/docs/diagnostics/): صفوف القياس عن بُعد في وقت التشغيل وحالة القدرة.
