---
title: "محدّث تلقائي لتطبيقات سطح المكتب بـ Rust: فحوصات التحديث في GPUI"
label: "المحدّث التلقائي"
description: "ما تفعله أداة التحديث في gpui-starter: فحص بيان JSON وإشعار المستخدم وتثبيت ملف ثنائي مهيّأ وموقّع بـ Ed25519. لا تقوم بتنزيل التحديثات."
---

يقوم المحدّث (`src/services/updater/mod.rs`) بأمرين. يفحص بيان JSON بحثًا عن إصدار أحدث ويُشعر المستخدم، وعند بدء التشغيل يثبّت ملفًا ثنائيًا موقّعًا جهّزه مكوّن آخر مسبقًا. لا يقوم بتنزيل التحديثات.

إنه نقطة انطلاق وليس نظام تحديث مكتملًا. قبل شحنه:

- **فعّل الميزة.** ابنِ مع `--features updater`. لا تتضمنها الحزمة الافتراضية `standard`. تتضمنها `full`.
- **أضف الميزة إلى بناءات التحزيم.** تبني السكربتات و`.github/workflows/release.yml` بالميزات الافتراضية، لذا فإن الحزم الناتجة لا تحتوي على المحدّث حتى عند ضبط `GPUI_UPDATE_MANIFEST_URL`.
- **استبدل المفتاح العام.** الملف الملتزم `src/services/updater_public_key.bin` هو عنصر نائب مكوّن من 32 بايت صفرية ولا يوفر أي حماية. راجع [توليد المفاتيح](#generating-keys).
- **فعّل الفحوصات التلقائية.** هي معطّلة افتراضيًا.
- **اكتب خطوة التنزيل.** اجلب الحزمة، وجهّزها، واكتب [علامة الاستبدال](#applying-an-update).

## دورة حياة التحديث

تكون الحالة واحدة من خمس حالات:

```flow
`Idle`

`Checking`
  `UpToDate`
  `Available { version, notes }`
  `Error`  # on failure
```

```rust
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Available { version: String, notes: String },
    Error(String),
}
```

تُخزَّن الحالة الحالية في المتغير العام `UpdateSnapshot` في GPUI. اقرأها عبر `updater::snapshot(cx)`. يعرضها شريط الحالة في `src/shell/status_bar.rs`.

### متى تحدث الفحوصات

تعمل الفحوصات التلقائية عند محفّزين. يتطلب كلاهما أن يكون مفتاح الإعداد `update_check_on_startup` بقيمة `true` (الافتراضي `false`) ورابط بيان مختلفًا عن العنصر النائب (`auto_checks_enabled` في `src/services/updater/mod.rs`).

1. **بدء التشغيل**: بعد 5 ثوانٍ من استدعاء `initialize(cx)`.
2. **دوريًا**: كل 4 ساعات، فقط عندما تكون الحالة `Idle` أو `UpToDate` أو `Error`.

قبل كل فحص، يتحقق المحدّث من الاتصال. إذا كان التطبيق غير متصل، يفشل الفحص فورًا ويدخل مسار إعادة المحاولة.

## التهيئة

استدعِ `initialize` أثناء بدء تشغيل التطبيق، بعد تثبيت بيئة تشغيل Tokio:

```rust
gpui_starter::updater::initialize(cx);
```

تثبّت المتغير العام `UpdateSnapshot` وتبدأ حلقات الفحص. توجد الدالة فقط مع ميزة Cargo المسماة `updater`، والتي تفعّل `notifications` أيضًا.

## فحص التحديثات

لا توجد نقطة دخول عامة لفحص يدوي. توجد `check_for_updates` في الوحدة الخاصة `check`، لذا لا يمكن للكود خارج `src/services/updater/` استدعاؤها.

إذا كانت الحالة `Checking` بالفعل، لا يفعل الاستدعاء شيئًا. على wasm، يُبلّغ الفحص عن `UpToDate` دون جلب أي بيان. عند النجاح، يُقارن إصدار البيان بالإصدار المشغَّل. إذا كان إصدار البيان أحدث، تصبح الحالة `Available` ويُسجَّل إشعار. يصل الإشعار إلى نظام التشغيل فقط عندما يفعّل المستخدم الإشعارات.

## تطبيق التحديث

لا ينزّل القالب ملفات التحديث ولا يكتب علامة الاستبدال. يجب على كود التنزيل أو المثبّت الخاص بك كتابة `pending-swap.json` داخل مجلد `updates` تحت دليل بيانات التطبيق. للعلامة ثلاثة حقول:

- `source_path`: الملف التنفيذي المجهّز، كملف واحد.
- `version`: يجب أن يكون أحدث من الإصدار المشغَّل.
- `signature`: توقيع Ed25519 مرمّز بـ base64 على بصمة SHA-256 للملف المجهّز.

تعمل `check_pending_swap` عند بدء التشغيل وتتعامل مع العلامة كما يلي:

- إذا لم يكن `version` أحدث، تُحذف العلامة ولا يتغير شيء.
- إذا كان `signature` فارغًا أو فشل التحقق، تُحذف العلامة ولا يُثبّت شيء وتصبح الحالة `Error`.
- وإلا يُستبدل الملف التنفيذي المشغَّل. إذا فشل الاستبدال، تبقى العلامة وتصبح الحالة `Error`.

لا تعمل حزمة macOS بصيغة `.app` كمصدر. يحتوي الكود على استبدال حزمة، لكن التحقق من التوقيع يعمل أولًا ويقرأ `source_path` كملف. الحزمة دليل وليست ملفًا، لذا تفشل القراءة ويُرفض التحديث.

## صيغة البيان

يجلب المحدّث بيان JSON من الرابط المحدد وقت الترجمة (راجع [رابط البيان](#manifest-url)). يستخدم هذا المثال قيمًا افتراضية:

```json
{
  "version": "1.2.0",
  "release_notes": "Fixed crash on startup.",
  "platforms": {
    "macos-aarch64": {
      "url": "https://github.com/<owner>/<repo>/releases/download/v1.2.0/GPUI-Starter-1.2.0.dmg",
      "signature": "base64-encoded-ed25519-signature",
      "size": 84926864
    },
    "windows-x86_64": {
      "url": "https://github.com/<owner>/<repo>/releases/download/v1.2.0/GPUI-Starter-1.2.0-x86_64-windows.exe",
      "signature": "base64-encoded-ed25519-signature",
      "size": 42318848
    }
  }
}
```

يؤثر `version` و`release_notes` فقط في الفحص. يحلل المحدّث `platforms`، لكن لا يوجد كود يقرأ `url` أو `signature` أو `size` لكل منصة. لا تُحقَّق التوقيعات في البيان داخل التطبيق. يُحقَّق توقيع علامة الاستبدال فقط (راجع [تطبيق التحديث](#applying-an-update)). تكون القيمة الافتراضية لـ `release_notes` و`platforms` فارغة عند حذفهما.

يستخدم البيان المولَّد المفاتيح التالية: `macos-aarch64` و`macos-x86_64` (يشير كلاهما إلى ملف DMG الشامل)، و`windows-x86_64` (ملف exe المجرد). ولا يحتوي على مدخل لـ Linux.

## الإعدادات

### رابط البيان

يُقرأ الرابط وقت الترجمة من متغير البيئة `GPUI_UPDATE_MANIFEST_URL`:

```bash
GPUI_UPDATE_MANIFEST_URL=https://releases.myapp.com/manifest.json cargo build --release --features updater
```

إذا لم يُضبط، يكون الرابط هو العنصر النائب `https://releases.example.com/manifest.json`، وتبقى الفحوصات التلقائية معطّلة. يضبطه سير عمل الإصدار على `https://<owner>.github.io/<repo>/manifest.json`.

تتطلب بعض سكربتات البناء أن يكون المتغير غير مضبوط وتتطلب أخرى أن يكون مضبوطًا. تفشل `build-deb.sh` و`build-rpm.sh` و`build-flatpak.sh` إذا كان مضبوطًا. وتفشل `build-appimage.sh` و`build-windows-portable.sh` إذا لم يكن مضبوطًا.

### قنوات التحديث

يُقرأ مفتاح الإعداد `update_channel` (الافتراضي `"stable"`) عند بدء التشغيل ويُخزَّن في `UpdateSnapshot.update_channel`. القيم المعروفة هي `stable` و`beta` و`nightly`. تثير القيم الأخرى تحذير فحص إعدادات. تعود القيمة الفارغة إلى `stable`. لا تغيّر القناة رابط البيان أو فحص الإصدار. ولا توجد دالة تغيير أثناء التشغيل.

### إعادة المحاولة والتراجع

يضبط الفحص الفاشل الحالة على `Error` ويعيد المحاولة بعد 30 ثانية، ثم 60 ثانية، ثم 120 ثانية. بعد فشل المحاولة الثالثة، يرسل المحدّث إشعار "Update check failed" ويتوقف عن إعادة المحاولة. يظل المؤقت الدوري يشغّل الفحوصات من حالة `Error`. يعيد الفحص الناجح عدّاد إعادة المحاولة إلى الصفر.

### ثوابت التوقيت

| الثابت | القيمة | الغرض |
|--------|--------|-------|
| `STARTUP_CHECK_DELAY_SECS` | 5 | التأخير قبل أول فحص بعد التشغيل |
| `PERIODIC_CHECK_INTERVAL_SECS` | 14400 (4h) | الوقت بين الفحوصات التلقائية |
| `MAX_UPDATE_RETRIES` | 3 | الحد الأقصى لمحاولات إعادة الفحص |
| `RETRY_BASE_DELAY_SECS` | 30 | التأخير الأساسي للتراجع الأسي |

## توقيع Ed25519

يُحقَّق توقيع العلامة مقابل المفتاح العام الخام المكوّن من 32 بايت في `src/services/updater_public_key.bin`، والمترجَم داخل التطبيق عبر `include_bytes!`. الملف الملتزم عنصر نائب مكوّن من أصفار فقط. يمكن تزوير التوقيعات مقابل ذلك المفتاح، لذا استبدله قبل شحن المحدّث.

### توليد المفاتيح

ولّد زوج مفاتيح باستخدام حزمة `cryptography` في Python:

```bash
python3 -c "
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat
key = Ed25519PrivateKey.generate()
pub = key.public_key().public_bytes(Encoding.Raw, PublicFormat.Raw)
open('updater_public_key.bin', 'wb').write(pub)
import base64; print(base64.b64encode(key.private_bytes_raw()).decode())
"
```

ضع `updater_public_key.bin` في `src/services/updater_public_key.bin`. وخزّن المفتاح الخاص المرمّز بـ base64 المطبوع كسر GitHub باسم `UPDATE_SIGNING_KEY`.

## خط أنابيب الإصدار

يعمل `.github/workflows/release.yml` عند دفع وسم `v*` أو عند التشغيل اليدوي مع إدخال الإصدار. يجب أن يطابق الوسم قيمة `version` في `Cargo.toml`، وإلا تفشل مهمة النشر.

1. **البناء**: تبني `build-macos` ملفًا ثنائيًا شاملًا وتحزم ملفات DMG. توقّع وتوثّق حزمة `.app` عند ضبط أسرار Apple، وتوقّعها توقيعًا مؤقتًا (ad hoc) عدا ذلك. تنتج `build-linux` أرشيفات tarball وحزم deb وrpm وAppImage لكل معمارية. تنتج `build-windows` ملف exe المجرد، وملف zip، ومثبّت Inno Setup. تنتج `build-flatpak` حزمة Flatpak. ترفع كل مهمة مخرجاتها. لم يُنشر أي إصدار من هذه المجموعة الكاملة بعد: أحدث إصدار منشور، v0.2.0، يحتوي على ملف Apple Silicon DMG واحد.
2. **النشر**: تعمل `publish-release` بعد انتهاء جميع مهام البناء وفحص CI. تكتب `SHA256SUMS.txt`، وتنشئ إصدار GitHub بجميع الأصول، ثم تشغّل `scripts/generate-manifest.sh`.
3. **التوقيع**: يأخذ `generate-manifest.sh` بصمة SHA-256 لملف DMG وملف Windows exe، ويوقّع كل بصمة بـ `UPDATE_SIGNING_KEY`، ويكتب `manifest.json`. بدون هذا السر، تفشل هذه الخطوة بعد إنشاء إصدار GitHub بالفعل.
4. **النشر على Pages**: يدفع `manifest.json` إلى فرع `gh-pages`. يجب أن يخدم GitHub Pages ذلك الفرع، وإلا فلن يُحل رابط البيان.

## قراءة الحالة في الواجهة

```rust
let snap = updater::snapshot(cx);
match &snap.status {
    UpdateStatus::Available { version, notes } => {
        // Show "Update available: v{version}" with notes
    }
    UpdateStatus::Error(err) => { /* show error */ }
    _ => {}
}
```

## وثائق ذات صلة

- [الإشعارات](/ar/docs/notifications/): كيف تصل تنبيهات التحديث للمستخدم
- [البدء السريع](/ar/docs/getting-started/): نظرة عامة على إعداد المشروع وبنيته
- [البنية](/ar/docs/architecture/): كيف تعمل الخدمات والمتغيرات العامة والإجراءات معًا
- [CI/CD لتطبيقات سطح المكتب بـ Rust](/blog/rust-desktop-ci-cd-guide/): سير عمل الإصدار
- [توزيع تطبيقات سطح المكتب بـ Rust](/blog/rust-desktop-app-distribution/): التحزيم والتوقيع والتوثيق
- [دليل أمان تطبيقات سطح المكتب بـ Rust](/blog/rust-desktop-security-guide/): التوقيع والتحقق والتسليم الآمن
