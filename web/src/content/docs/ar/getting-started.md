---
title: "البدء مع gpui-starter: التثبيت والتشغيل"
label: البدء
description: "ثبّت إصدار Rust nightly المثبّت، واستنسخ gpui-starter، وشغّل تطبيق سطح المكتب بـ GPUI على macOS أو Linux أو Windows. يغطي أعلام الميزات وبنية المشروع."
---

لتشغيل gpui-starter، ثبّت إصدار Rust nightly المثبّت وأي حزم نظام يحتاجها نظامك، واستنسخ المستودع، ثم شغّل `cargo run`. أحدث إصدار منشور، v0.2.0، يتضمن ملف DMG لـ macOS Apple Silicon فقط، لذا تُبنى الأنظمة الأخرى من الكود المصدري.

## المتطلبات الأساسية

- **Rust**: الإصدار `nightly-2026-10-31`، يُثبَّت بالأمر `rustup toolchain install nightly-2026-10-31`. يثبّته كل من CI وjustfile لأن إصدارات nightly بدءًا من 2026-11-01 تفشل في بناء GPUI بالخطأ E0391. الإصدار 2024.
- **macOS** هو الهدف الأساسي. يُبنى ويُختبر **Linux** (X11 وWayland) و**Windows** في CI.
- **حزم Linux.** على Debian أو Ubuntu، شغّل `scripts/install-linux-deps.sh` من نسخة المستودع. يستخدمه CI على Ubuntu 24.04. على Fedora وArch، يتوقف السكربت ويطبع أمر `dnf` أو `pacman` المطابق. إعداد Nix موجود في ملف [CONTRIBUTING.md](https://github.com/freeoxide/gpui-starter/blob/master/CONTRIBUTING.md#linux).
- **Windows**: أدوات بناء Visual Studio Build Tools مع حمل عمل C++. للبناء من Git Bash، راجع قسم Windows في ملف [CONTRIBUTING.md](https://github.com/freeoxide/gpui-starter/blob/master/CONTRIBUTING.md#windows).

## بدء سريع

```bash
git clone https://github.com/freeoxide/gpui-starter.git gpui-app
cd gpui-app
rustup override set nightly-2026-10-31
cargo run
```

لا يحتوي المستودع على ملف `rust-toolchain.toml`، لذا يختار `rustup override` الإصدار المثبّت لهذا المجلد.

يحتوي البناء الافتراضي على تسع صفحات. يبني `cargo run --no-default-features` التطبيق المصغر بأربع صفحات، ويبني `cargo run --all-features` العرض التوضيحي المكوّن من 25 صفحة.

لاختيار الوحدات، أنشئ مشروعًا باستخدام [مولّد المشاريع](/ar/docs/cli/) بدلًا من الاستنساخ:

```bash
cargo install gpui-starter --locked
gpui-starter new my-app --preset minimal
```

يبني `cargo install` المولّد من الكود المصدري. تسرد [صفحة مولّد المشاريع](/ar/docs/cli/#install-the-generator) الملفات التنفيذية الجاهزة التي لا تتطلب Rust لتثبيتها. في كلتا الحالتين يحتاج المشروع المولّد إلى سلسلة أدوات Rust المذكورة في [المتطلبات الأساسية](#prerequisites).

يقبل `--preset` القيم `minimal` (4 صفحات)، أو `standard` (الافتراضي، 9 صفحات)، أو `full` (25 صفحة). يضيف `--features music,canvas` وحدات إضافية. يطلب الأمر تأكيدًا قبل كتابة الملفات. وعند عدم وجود طرفية، مرّر `--yes`.

يسرد الشريط الجانبي للتطبيق الافتراضي تسع صفحات: **Home** و**Form** و**Settings** و**Notifications** و**Diagnostics** و**Query Playground** و**Error Playground** و**About** و**Sign In**. اضغط `Cmd+K` (`Ctrl+K` على Linux وWindows) لفتح لوحة الأوامر. وتوجد السمات في القائمة الفرعية Theme ضمن قائمة التطبيق.

## بنية المشروع

كل مجلد تحت `src/` يمثل طبقة، ولا تستورد الطبقة إلا من الطبقات التي تحتها. يسرد `src/CONTEXT.md` الترتيب، ويتحقق `tests/architecture.rs` منه. الملفات الرئيسية:

```text
gpui-app/
├── Cargo.toml              # Workspace root and app crate
├── build.rs                # Windows icon resource (winresource)
├── src/
│   ├── main.rs             # Entry point
│   ├── lib.rs              # Re-exports
│   ├── app/                # Startup, windows, restart
│   ├── foundation/         # Error types, ids, URL scheme, locale codes
│   ├── runtime/            # Capabilities and event queue
│   ├── shell/              # UI chrome
│   │   ├── root/           # AppRoot layout: title bar + sidebar + content
│   │   ├── page.rs         # Page enum with titles and icons
│   │   ├── menus.rs        # App menu + title-bar menus
│   │   ├── tray/           # Tray icon (macOS, Windows)
│   │   ├── route.rs        # Page routing
│   │   └── account_menu.rs # Title-bar account menu
│   ├── features/           # Pages and feature modules
│   │   ├── command_palette.rs  # Command palette (Cmd+K or Ctrl+K)
│   │   └── pages/
│   │       ├── home.rs         # Welcome page
│   │       ├── form_page.rs    # Registration form with validation
│   │       ├── settings/       # Notifications, session and developer sections
│   │       ├── about.rs        # About page
│   │       ├── diagnostics/    # Runtime diagnostics
│   │       └── notifications.rs # Notification center
│   ├── services/           # Business logic
│   │   ├── i18n.rs         # Localization helpers (rust-i18n)
│   │   ├── notifications/  # Notification backend + inbox
│   │   ├── crash_report.rs # Panic report generation
│   │   ├── telemetry/      # Telemetry with consent gate
│   │   ├── undo_stack.rs   # Generic undo/redo
│   │   └── updater/        # Update check and staged swap
│   ├── platform/           # OS abstraction
│   │   ├── filesystem/     # File system access
│   │   └── process/        # Single-instance lock
│   ├── persistence/        # SQLite database + migrations
│   ├── state/              # Config store + state migrations
│   ├── gallery/            # Component gallery (gallery feature)
│   └── ui/                 # Reusable widgets
├── themes/                 # 24 JSON theme files (hot-reloadable)
└── locales/
    ├── en.yml              # English translations
    └── zh-CN.yml           # Simplified Chinese translations
```

## محتويات البناء الافتراضي

الصفوف المميزة باسم ميزة تكون معطّلة افتراضيًا. فعّل أحدها مثلًا عبر `cargo run --features updater`.

| الميزة | التفاصيل |
|---------|---------|
| تنقل متعدد الصفحات | شريط جانبي بـ 9 صفحات وتوجيه بأسلوب الروابط |
| السمات | 40 نوعًا في 24 ملفًا، تشمل Catppuccin وTokyo Night وGruvbox وSolarized. يُعاد تحميل الملفات في `themes/` عند الحفظ أثناء التشغيل من المستودع. |
| التدويل (i18n) | الإنجليزية والصينية المبسطة عبر rust-i18n. راجع [إضافة لغة](/ar/docs/i18n/). |
| التحقق من النماذج | gpui-form وkoruma مع تسميات وأوصاف مترجمة |
| مشغّل الأوامر | لوحة الأوامر عبر Cmd+K / Ctrl+K |
| أيقونة شريط النظام (`platform-pack`) | أيقونة شريط النظام على macOS وWindows. لا توجد على Linux. |
| حفظ SQLite | مخزن مفاتيح وقيم، وسجل أخطاء، وتقارير أعطال مع ترحيلات المخطط. تُحفظ الإعدادات في `state.json` وليس في SQLite. |
| التخزين الآمن | تكامل مع حلقة مفاتيح النظام للأسرار |
| أداة التحديث التلقائي (`updater`) | تتحقق من بيان التحديث، وعند التشغيل تطبّق تحديثًا جاهزًا بعد التحقق من توقيع Ed25519. لا تقوم بتنزيل التحديثات. |
| التراجع/الإعادة | التراجع والإعادة لتغييرات الوضع الفاتح/الداكن، في قائمة Edit ولوحة الأوامر |
| مثيل واحد | يؤدي تشغيل نسخة ثانية إلى رفع النافذة الحالية |
| تقارير الأعطال | تُحفظ تقارير panic على القرص وتُعرض في صفحة Diagnostics |
| AccessKit | شجرة إمكانية الوصول لقارئات الشاشة |
| القياس عن بُعد | معطّل افتراضيًا؛ يتطلب موافقة |

## أول تعديل لك

افتح `locales/en.yml` وغيّر `home_title`، وهو العنوان في الصفحة الرئيسية:

```yaml
home_title: "Welcome to GPUI Starter"
```

تُضمَّن ملفات اللغة في الملف التنفيذي عند البناء، لذا أعد تشغيل `cargo run`.

لإضافة صفحة:

1. أنشئ الوحدة في `src/features/pages/` وصدّرها من `src/features/pages/mod.rs`.
2. أضف عنصرًا إلى `Page` في `src/shell/page.rs`، مع فروعه في `title` و`title_key` و`host` و`icon`، وأضفه إلى `all()`. يقرأ الشريط الجانبي `Page::all()`.
3. أضف فرعًا إلى `create_page` في `src/shell/root/app_root/state.rs`.
4. أضف مفتاح `nav_` للعنوان في `locales/en.yml` و`locales/zh-CN.yml`.
5. أضف الصفحة إلى القائمة المتوقعة في `tests/e2e_navigation.rs`.

يحتوي [دليل التوجيه](/ar/docs/routing/) على الكود لكل خطوة ويغطي الروابط العميقة.

## الخطوات التالية

- [السمات](/ar/docs/themes/) - تخصيص الألوان أو إضافة سمتك الخاصة عبر ملف JSON
- [التدويل](/ar/docs/i18n/) - إضافة لغات جديدة بملفات YAML
- [النماذج](/ar/docs/forms/) - بناء نماذج محقّقة باستخدام gpui-form وkoruma
- [البنية المعمارية](/ar/docs/architecture/) - كيف تعمل الكيانات والعناصر العامة والاشتراكات في GPUI
- [مشغّل الأوامر](/ar/docs/command-launcher/) - إضافة أوامرك الخاصة إلى لوحة الأوامر
- [الاختبار](/ar/docs/testing/) - كتابة اختبارات للعروض والخدمات والكيانات

هل أنت جديد على GPUI؟ اقرأ [مقدمة إلى GPUI](/blog/getting-started-with-gpui/) في المدونة، أو قارنه بخيارات أخرى في [مقارنة أطر واجهات Rust](/blog/rust-gui-frameworks-comparison-2026/).
