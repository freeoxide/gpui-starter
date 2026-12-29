---
title: "تخزين الأسرار في سلسلة مفاتيح النظام من Rust وGPUI"
label: "التخزين الآمن"
description: "خزّن الرموز في macOS Keychain أو Windows Credential Manager أو Linux keyutils من تطبيق GPUI، وتعرّف على أيها يبقى بعد إعادة التشغيل."
---

تحفظ وحدة `secure_storage` (`src/services/secure_storage.rs`) القيم السرية في مخزن بيانات الاعتماد الخاص بنظام التشغيل. تغلّف الوحدة حزمة [keyring](https://crates.io/crates/keyring) (الإصدار v3.6.3) وتوفّر خمس دوال: `initialize` و`snapshot` و`set_secret` و`get_secret` و`delete_secret`. تبقى القيم السرية خارج SQLite ومخرجات السجل.

تُترجم الوحدة فقط مع ميزة `auth-core`. تفعّلها الحزمة الافتراضية `standard`. البناءات التي تستخدم `--no-default-features` تستبعدها. على Linux، تُفقد الأسرار المخزّنة عند إعادة التشغيل (راجع [مخازن بيانات اعتماد المنصات](#مخازن-بيانات-اعتماد-المنصات)).

## مخازن بيانات اعتماد المنصات

| المنصة | الخلفية |
|--------|---------|
| macOS | Keychain Services (`apple-native`) |
| Linux | Kernel keyutils (`linux-native`) |
| Windows | Credential Manager (`windows-native`) |

تُختار الخلفية وقت الترجمة من ميزات التبعية `keyring` في `Cargo.toml`. احتفظ بالميزات الثلاث جميعها. أي منصة بدون ميزة مخزنها تعود احتياطيًا إلى المحاكي داخل الذاكرة الخاص بـ keyring، حيث تُتجاهل عمليات الكتابة ولا تجد عمليات القراءة شيئًا.

تخزّن خلفية Linux الأسرار في ذاكرة النواة ولا تحتاج إلى خدمة Secret Service. تمسحها إعادة التشغيل، فيضطر المستخدمون إلى تسجيل الدخول مجددًا. يمكن للأسرار البقاء بعد تسجيل الخروج: تربطها keyring أيضًا بـ [حلقة المفاتيح الدائمة](https://man7.org/linux/man-pages/man7/persistent-keyring.7.html) للمستخدم، والتي تنتهي صلاحيتها بعد المدة المحددة في `/proc/sys/kernel/keys/persistent_keyring_expiry` ما لم يُوصل إليها مرة أخرى. يصف [توثيق keyring keyutils](https://docs.rs/keyring/3.6.3/keyring/keyutils/index.html) هذا السلوك.

للاحتفاظ بالأسرار عبر عمليات إعادة التشغيل على Linux، بدّل تبعية `keyring` إلى إحدى ميزات Secret Service مثل `sync-secret-service` أو `linux-native-sync-persistent`. لا يفعّل القالب أيًا منهما.

## فحص التوفر والوضع المتدهور

عند بدء التشغيل، يستدعي `src/app/init.rs` الدالة `secure_storage::initialize(cx)`. تبني مدخل keyring باسم `gpui-starter` / `availability-check`. لا يقرأ الفحص أو يكتب أي بيانات اعتماد، لذا فهو لا يثبت أن سلسلة المفاتيح تمنح الوصول.

إذا فشل الفحص، تسجّل اللقطة الخطأ وتُوسَم القدرة `secure_storage` بأنها `degraded` مع ضبط `enabled` على false.

اقرأ الحالة الحالية في أي وقت:

```rust
let snap = secure_storage::snapshot(cx);
if !snap.available {
    // keyring is unreachable, show degraded UI
}
```

تظهر صفوف القدرات في صفحة [التشخيص](/ar/docs/diagnostics/).

## مرجع الواجهة البرمجية

تستقبل `initialize` و`set_secret` و`get_secret` و`delete_secret` المعامل `&mut App`. تستقبل `snapshot` المعامل `&App`. على wasm، تُبلّغ `initialize` عن عدم توفر المخزن، وتعيد كل عملية قراءة وكتابة وحذف خطأً.

### `initialize`

```rust
pub fn initialize(cx: &mut App)
```

استدعها مرة واحدة أثناء بدء التشغيل. تفحص سلسلة المفاتيح، وتضبط المتغير العام `SecureStorageSnapshot`، وتسجّل القدرة. لا تعيد شيئًا.

### `snapshot`

```rust
pub fn snapshot(cx: &App) -> SecureStorageSnapshot
```

تعيد نسخة من الحالة الحالية. إذا لم تعمل `initialize` بعد، تعيد لقطة افتراضية بقيمة `available` تساوي false.

### `set_secret`

```rust
pub fn set_secret(
    service: &str,
    key: &str,
    value: &str,
    cx: &mut App,
) -> Result<(), SecureStorageError>
```

تكتب القيمة. عند النجاح، تمسح `last_error`. عند الفشل، تخزّن نص الخطأ في `last_error` وتعيد الخطأ.

### `get_secret`

```rust
pub fn get_secret(
    service: &str,
    key: &str,
    cx: &mut App,
) -> Result<Option<SharedString>, SecureStorageError>
```

تعيد `Ok(Some(value))` إذا كان المدخل موجودًا، و`Ok(None)` إذا لم يكن موجودًا، و`Err` إذا فشلت القراءة. تمسح `last_error` عند النجاح. تترك القراءة الفاشلة `last_error` دون تغيير.

### `delete_secret`

```rust
pub fn delete_secret(
    service: &str,
    key: &str,
    cx: &mut App,
) -> Result<(), SecureStorageError>
```

تعيد `Ok(())` عندما لا يكون هناك مدخل. تعيد `Err` لأي فشل آخر. تحدّث `last_error` في كلتا النتيجتين.

تحجب `set_secret` و`get_secret` و`delete_secret` خيط الاستدعاء حتى تستجيب سلسلة المفاتيح. يشغّل عرض الإعدادات في القالب المتغيرات `*_blocking` الخاصة بالحزمة من مهمة خلفية؛ راجع `spawn_keyring_demo` في `src/features/pages/settings/dev_sections/runtime_sections.rs`.

## أنواع الأخطاء

```rust
#[derive(Debug, thiserror::Error)]
pub enum SecureStorageError {
    EntryCreation { service: String, key: String, reason: String },
    SetFailed { service: String, key: String, reason: String },
    GetFailed { service: String, key: String, reason: String },
    DeleteFailed { service: String, key: String, reason: String },
}
```

يحمل كل متغير الخدمة والمفتاح ونص السبب. السبب نص وليس `keyring::Error` حتى يُترجم الـ enum على wasm، حيث تغيب حزمة keyring.

## النمط المرجعي: معرّفات غير شفافة في SQLite

احتفظ بالمراجع في قاعدة البيانات وبالقيم في سلسلة المفاتيح. لا تستخدم وحدة المصادقة في القالب جدول مراجع. بل تحفظ JSON رمز كل مزوّد في سلسلة المفاتيح تحت الخدمة `gpui-starter.auth`، مفهرسًا بمعرّف المزوّد.

أسماء الجداول والأعمدة في المثال توضيحية. لا يحتوي القالب على جدول `secret_refs`.

```sql
-- WRONG: secret value in the database
INSERT INTO environments (name, api_token) VALUES ('prod', 'sk-abc123');

-- CORRECT: opaque reference in the database
INSERT INTO secret_refs (id, service, key) VALUES (?, 'gpui-starter', 'prod-api-token');
-- actual value lives in the OS keyring under service='gpui-starter', key='prod-api-token'
```

لقراءة سر، حمّل صف المرجع ثم استدعِ `get_secret` بالخدمة والمفتاح المخزّنين. يغطي [دليل البنية](/ar/docs/architecture/) هذه القاعدة في قسم الأسرار.

## استخدام الأسرار في عرض

```rust
use crate::secure_storage;

fn save_api_token(token: &str, window: &mut Window, cx: &mut Context<SettingsView>) {
    let message = match secure_storage::set_secret(
        "gpui-starter",
        "api-token",
        token,
        cx,
    ) {
        Ok(()) => "API token saved to keyring".to_string(),
        Err(err) => format!("Failed to save token: {err}"),
    };
    window.push_notification(message, cx);
}

fn load_api_token(cx: &mut Context<SettingsView>) -> Option<String> {
    secure_storage::get_secret("gpui-starter", "api-token", cx)
        .ok()
        .flatten()
        .map(|s| s.to_string())
}
```

يُجري هذا المثال استدعاءات سلسلة المفاتيح على خيط الواجهة. في تطبيق فعلي، شغّلها من مهمة خلفية.

تحدّث `set_secret` قيمة `last_error`، لذا تعرض صفحة التشخيص فشل الكتابة دون ربط إضافي.

## سياسة التسجيل

تسجّل كل عملية عبر `tracing` بالهدف `gpui_starter::secure_storage`. تحمل أسطر السجل حقلي `service` و`key` ولا تحمل القيمة أبدًا:

```rust
tracing::info!(
    target: "gpui_starter::secure_storage",
    service,
    key,
    "secret written"
);
```

يتّبع أي كود جديد يمس الأسرار القاعدة نفسها: سجّل المعرّف وليس الحمولة.

## الاختبار بدون سلسلة مفاتيح النظام

توفّر الوحدة دوال حرة، لذا لا يستطيع الاختبار استبدالها. ضع سمة أمام الاستدعاءات، كما يفعل `gpui-auth` مع `TokenStore` و`KeyringStore` في `src/services/auth.rs`. امنح الاختبارات تنفيذًا داخل الذاكرة للسمة.

لاختبارات الواجهة، اضبط المتغير العام `SecureStorageSnapshot` بقيمة `available: false` لاختبار المسار المتدهور.

تستخدم اختبارات `keyring_store` في `src/services/auth.test.rs` سلسلة مفاتيح النظام الحقيقية وتتخطى الاختبار عندما يفيد الفحص بعدم توفرها.

## إبقاء الأسرار خارج الإعدادات المصدَّرة

لا يحتوي القالب على تصدير للإعدادات. إذا أضفت واحدًا:

1. استبدل القيم السرية بعناصر نائبة أو احذفها.
2. خزّن زوج الخدمة والمفتاح فقط، حتى يتمكن الإعداد المستورد من إعادة ربط الأسرار على الجهاز الهدف.
3. لا تسجّل القيم السرية الخام أبدًا.
