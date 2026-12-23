---
title: "اختبار تطبيقات GPUI باستخدام TestAppContext"
label: الاختبار
description: "اختبار تطبيقات GPUI بلغة Rust: اختبارات الوحدة العادية، اختبارات الكيانات والنوافذ باستخدام TestAppContext، المهام غير المتزامنة، لقطات insta، وأوامر اختبار gpui-starter."
---

يحصل المنطق الذي لا يعتمد على GPUI على سمة `#[test]` العادية. أما الشيفرة التي تنشئ كيانات أو تقرأ متغيرات عامة أو تفتح نوافذ أو تشغّل مهام في الخلفية فتستخدم `#[gpui_kit::test]`. لتشغيل اختبارات القالب، استخدم `cargo test -p gpui-starter --all-features`. لفهم ترابط الطبقات، راجع [البنية المعمارية](/ar/docs/architecture/).

## اختيار سمة الاختبار

| السمة | الاستخدام | ما يستقبله الاختبار |
|-----------|---------|---------------|
| `#[test]` | التحليل، التحقق، نماذج البيانات، وآلات الحالة دون أنواع GPUI | لا شيء إضافي |
| `#[gpui_kit::test]` | الكيانات (`cx.new()`)، المتغيرات العامة، النوافذ | `&mut TestAppContext` |
| `#[gpui_kit::test] async fn` | المهام، المؤقتات، القنوات | `&mut TestAppContext`، مع `cx.run_until_parked()` لتشغيل العمل المعلّق |

الاستيراد الشامل (glob import) لحزمة `gpui_kit` داخل وحدة اختبار يجلب ماكرو `test` الخاص بـ GPUI إلى النطاق ويحجب `#[gpui_kit::test]`. استورد العناصر بالاسم.

## اختبارات الوحدة

يحمل `UndoModel` في مكدس التراجع بيانات عادية دون أي اعتماد على GPUI، لذا فإن اختباراته دوال `#[test]` عادية. يحتوي `src/services/undo_stack.test.rs` على:

```rust
use super::*;

fn sample_entry() -> UndoEntry {
    UndoEntry {
        label: "Switch Theme".to_string(),
        undo_label: "Undo Theme Switch".to_string(),
        redo_label: "Redo Theme Switch".to_string(),
        created_at: AppTimestamp::now(),
        kind: UndoKind::ThemeMode {
            before: ThemeMode::Light,
            after: ThemeMode::Dark,
        },
    }
}

#[test]
fn record_clears_redo_history() {
    let mut model = UndoModel {
        future: vec![sample_entry()],
        ..UndoModel::default()
    };
    model.record(sample_entry());
    assert_eq!(model.past.len(), 1);
    assert!(model.future.is_empty());
}

#[test]
fn pop_undo_sets_rejected_reason_when_empty() {
    let mut model = UndoModel::default();
    assert!(model.pop_undo().is_none());
    assert_eq!(model.last_rejected.as_deref(), Some("nothing to undo"));
}
```

## اختبارات نظام الملفات

استخدم `tempfile::tempdir()` للاختبارات التي تتعامل مع القرص. يُحذف المجلد تلقائياً عند إسقاط `TempDir`. يستخدم `tests/e2e_lifecycle.rs` هذه الطريقة لترحيلات SQLite:

```rust
#[test]
fn test_storage_initializes() {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("app.db");

    let conn = rusqlite::Connection::open(&db_path).expect("open connection");
    let version = gpui_starter::db_migrations::run_migrations(&conn).expect("run migrations");
    assert_eq!(version, 3, "migrations should bring schema to version 3");
    // ... more assertions in the source file
}
```

## الاختبار باستخدام TestAppContext

يشغّل `TestAppContext` المهام على منفّذ أحادي الخيط وحتمي. ويتطلب ميزة `test-support` في GPUI، وهي مفعّلة ضمن `[dev-dependencies]` في `Cargo.toml`. أنواع العروض في هذا القسم، مثل `Counter` و`MyView`، هي أمثلة توضيحية.

### حالة الكيان

```rust
use gpui_kit::{AppContext as _, TestAppContext};

#[gpui_kit::test]
fn test_entity_state(cx: &mut TestAppContext) {
    let entity = cx.new(|cx| Counter::new(cx));

    let initial = entity.read_with(cx, |counter, _| counter.count);
    assert_eq!(initial, 0);

    entity.update(cx, |counter, cx| {
        counter.count = 42;
        cx.notify();
    });

    let updated = entity.read_with(cx, |counter, _| counter.count);
    assert_eq!(updated, 42);
}
```

### النوافذ

تحتاج الاختبارات التي تعرض واجهات أو ترسل مدخلات إلى نافذة. افتح واحدة، ثم غلّف السياق بـ `VisualTestContext`. تُرجع الدالة المجهولة في `open_window` العرض نفسه، لا `Entity`:

```rust
use gpui_kit::{px, size, TestAppContext, VisualTestContext};

#[gpui_kit::test]
fn test_with_window(cx: &mut TestAppContext) {
    let handle = cx.open_window(size(px(600.), px(400.)), |_, cx| MyView::new(cx));
    let mut cx = VisualTestContext::from_window(handle.into(), cx);
    // send input or read state through `cx`
}
```

### الاختبارات غير المتزامنة

تستخدم الاختبارات غير المتزامنة `#[gpui_kit::test]` على دالة `async fn`. لا تعمل المهام المُنشأة إلا عندما ينتظرها الاختبار أو يستدعي `cx.run_until_parked()`:

```rust
#[gpui_kit::test]
async fn test_async_task(cx: &mut TestAppContext) {
    let entity = cx.new(|cx| MyComponent::new(cx));

    entity.update(cx, |comp, cx| comp.start_background_update(cx));

    let before = entity.read_with(cx, |comp, _| comp.value);
    assert_eq!(before, 0);

    cx.run_until_parked();

    let after = entity.read_with(cx, |comp, _| comp.value);
    assert_eq!(after, 10);
}
```

إذا قرأ تأكيد (assertion) قيمة كان يُفترض أن تضعها مهمة مُنشأة، فأضف `cx.run_until_parked()` قبله.

في الاختبارات التي تنتظر خيوطاً حقيقية أو مقابس نظام تشغيل، استدعِ `cx.executor().allow_parking()` أولاً ليتمكن المنفّذ من انتظار الأحداث الخارجية.

## محاكاة الخدمات الخارجية

توجد الأدوات المشتركة في `tests/common/mod.rs`. تعلن عنها ملفات `qa_*` و`snapshot_tests.rs` باستخدام `mod common;`. تحل `manifest_path()` مساراً نسبةً إلى جذر الحزمة، وتقرأ `read_file()` مساراً، وتقرأ `repo_file()` ملفاً من المستودع كسلسلة نصية.

بالنسبة إلى SQLite، افتح قاعدة بيانات في مجلد مؤقت كما في اختبار نظام الملفات أعلاه. لا يُجمّع `MemoryStorage` في `src/services/storage/memory.rs` إلا عند تعطيل `storage-sqlite`، لذا لا يمكن لاختبارات البناء الافتراضي استخدامه. وبالنسبة لرموز المصادقة، يطبّق `gpui_auth::InMemoryStore` السمة `TokenStore`.

بالنسبة لمتغيرات GPUI العامة، ثبّت قيمة باستخدام `cx.set_global(value)`. لا يوفّر `TestAppContext` الدالة `remove_global`، لذا أزل المتغير عبر `cx.update(|cx| cx.remove_global::<T>())`. وتستدعي الاختبارات التي تستخدم مكونات GPUI الدالة `cx.update(gpui_kit::init)` أولاً.

## اختبار التحقق من النماذج

تشتق هياكل النماذج `GpuiForm` و`Koruma`. يُفحص كل حقل يحمل سمة `#[koruma(...)]` عبر `validate()` التي تُرجع `Result`. نموذج المثال هو `RegistrationForm` في `src/features/pages/form_page.rs`. يعمل التحقق على قيم عادية دون الحاجة إلى سياق GPUI:

```rust
#[test]
fn empty_name_fails_validation() {
    let form = RegistrationForm {
        name: String::new(),
        email: "ada@example.com".to_string(),
        password: "secret".to_string(),
        phone: "+1 415 555 2671".to_string(),
        website: None,
    };
    assert!(form.validate().is_err());
}

#[test]
fn valid_form_passes() {
    let form = RegistrationForm {
        name: "Ada Lovelace".to_string(),
        email: "ada@example.com".to_string(),
        password: "secret".to_string(),
        phone: "+1 415 555 2671".to_string(),
        website: Some("https://example.com".to_string()),
    };
    assert!(form.validate().is_ok());
}
```

توضّح هذه الأمثلة النمط فقط وليست منسوخة من حزمة الاختبارات. راجع [النماذج](/ar/docs/forms/) لإعداد الحقول.

## اختبارات اللقطات (Snapshot tests)

يستخدم gpui-starter أداة `insta` مع خرج YAML. يغطي `tests/snapshot_tests.rs` القيم الافتراضية للإعدادات، وبنية ملفات السمات، وبيانات التحديث. اللقطات مضمّنة داخل الاختبار بحيث يظهر الناتج المتوقع مباشرة:

```rust
#[test]
fn test_config_default_serialization() {
    let config = AppConfig::default();
    insta::assert_yaml_snapshot!(
        &config,
        @r#"
        version: 1
        theme: Default Light
        scrollbar_show: ~
        locale: ~
        active_route:
          Page: Home
        # remaining fields
        "#
    );
}
```

المثال مختصر. يستورد `tests/snapshot_tests.rs` وحدة `updater`، لذا لا يُجمّع بالميزات الافتراضية. شغّله مع `--all-features`.

شغّل `cargo insta review` لقبول التغييرات أو رفضها. ثبّت الأمر عبر `cargo install cargo-insta`. تُكتب التغييرات المعلّقة إلى ملفات `*.pending-snap` التي يتجاهلها git.

## اختبارات التكامل

الملفات الموجودة في `tests/` هي أهداف تكامل تغطي السلوك عبر الوحدات التي لا تصل إليها اختبارات الوحدة.

### التنقّل

يفحص `tests/e2e_navigation.rs` تحليل الروابط العميقة وتسجيل صفحات الشريط الجانبي دون سياق GPUI. تغطي صفحة [التوجيه](/ar/docs/routing/) مخطط الروابط العميقة.

```rust
#[test]
fn test_route_parsing() {
    let cases = &[
        ("gpui-starter://home", AppRoute::Page(Page::Home)),
        ("gpui-starter://form", AppRoute::Page(Page::Form)),
        ("gpui-starter://settings", AppRoute::Page(Page::Settings)),
    ];

    for (url, expected) in cases {
        let parsed = AppRoute::parse_deep_link(url)
            .unwrap_or_else(|e| panic!("failed to parse {url}: {e}"));
        assert_eq!(parsed, *expected);
    }
}
```

### دورة الحياة

يغطي `tests/e2e_lifecycle.rs` خطاف الانهيار (panic hook)، وعلامة التعطل، وفرض النسخة الواحدة، والفحص الأولي لسطر الأوامر، وتحميل الإعدادات، وترحيلات التخزين.

## تشغيل الاختبارات

مرّر `--all-features` كلما بنى Cargo اختبارات التكامل. يفشل الأمر `cargo test` العادي في تجميع `tests/snapshot_tests.rs`.

```bash
# Root package, all features
cargo test -p gpui-starter --all-features

# Root package plus gpui-auth and the collab crates
just test

# Generator workspace, default and --no-default-features
just gen-test

# Tests in one module
cargo test -p gpui-starter --lib route

# One test by name
cargo test -p gpui-starter --lib pop_undo_sets_rejected_reason

# Print output from passing tests
cargo test -p gpui-starter --all-features -- --nocapture

# Backtrace on failure
RUST_BACKTRACE=1 cargo test -p gpui-starter --all-features

# Snapshot tests, then review changes
cargo test -p gpui-starter --all-features --test snapshot_tests
cargo insta review

# Integration targets
cargo test -p gpui-starter --all-features --test e2e_lifecycle --test e2e_navigation
```

## تنظيم الاختبارات

ضع اختبارات الوحدة في ملف مجاور بصيغة `*.test.rs` وصرّح عنه من الوحدة:

```rust
// src/services/undo_stack.rs
#[cfg(test)]
#[path = "undo_stack.test.rs"]
mod undo_stack_test;
```

يبدأ ملف الاختبار بـ `use super::*;` للوصول إلى عناصر الوحدة.
