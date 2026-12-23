---
title: "لوحة الأوامر لتطبيق GPUI (مشغّل Cmd+K)"
label: مشغّل الأوامر
description: "كيف تعمل لوحة الأوامر في gpui-starter: نافذة Cmd+K أو Ctrl+K المنبثقة، البحث التقريبي، التحقق من التوفر، وكيفية تسجيل أمر جديد."
---

مشغّل الأوامر هو لوحة الأوامر في gpui-starter. اضغط `Cmd+K` على macOS أو `Ctrl+K` على Linux وWindows لفتحه. الضغط على `/` يفتحه أيضاً ما لم يكن حقل نصي قيد التركيز. وعلى macOS وWindows، يفتحه الاختصار العام `Alt+Space` من تطبيقات أخرى عند تفعيل الإعداد `global_shortcut_enabled`. يرشّح المشغّل سجل الأوامر أثناء الكتابة وينفذ الأمر المحدد.

| الملف | المسؤولية |
|------|---------------|
| `src/features/command_palette.rs` | النافذة المنبثقة، حقل البحث، قائمة النتائج، والتعامل مع لوحة المفاتيح |
| `src/services/commands.rs` | `CommandId`، السجل `REGISTRY`، فحوصات التوفر، و`execute()` |

لخطوات البناء والتشغيل، راجع [دليل البدء السريع](/ar/docs/getting-started/). ولمعرفة كيف تترابط الأجزاء، راجع [نظرة عامة على البنية المعمارية](/ar/docs/architecture/).

## كيف يعمل

يفتح المشغّل نافذة من النوع `WindowKind::PopUp` متمركزة في الشاشة الرئيسية. يمنع المتغير العام `LauncherOpen` فتح نافذة ثانية، إذ يؤدي طلب الفتح الثاني إلى إغلاق المشغّل المفتوح.

```flow
User presses Cmd+K or Ctrl+K
  `ToggleSearch` action
  `open_launcher()`
  PopUp window with `LauncherRoot` entity
  `Launcher` entity  # search input + result list

User selects a command
  `LauncherEvent::Act(LauncherActionKind::Execute(CommandId))`
  `commands::execute(command_id, cx)`
  Window closes
```

يزيل `LauncherRoot` النافذة بمجرد فقدان التركيز عليها، لذا فإن النقر خارج النافذة المنبثقة يغلقها. الإغلاق المؤجل يسبب وميضاً على macOS.

## CommandId وCommandSpec

لكل أمر تنويعة في `CommandId`. يشتق التعداد `Serialize` و`Deserialize`. إذا أعدت تسمية تنويعة، فأضف اسماً بديلاً في serde حتى تظل القيم المحفوظة بالاسم القديم قابلة للتحميل.

كل إدخال في `REGISTRY` هو `CommandSpec`:

| الحقل | الغرض |
|-------|---------|
| `id` | قيمة `CommandId` المستخدمة للتنفيذ |
| `title_key` | مفتاح اللغة لعنوان الصف |
| `subtitle_key` | مفتاح اللغة للسطر أسفل العنوان |
| `icon` | الأيقونة `IconName` المعروضة بجانب العنوان |

ترسل أوامر التنقل مثل `OpenHome` الحدث `AppEventKind::Navigate(AppRoute)` على ناقل أحداث التطبيق. راجع [التوجيه والتنقل](/ar/docs/routing/).

## الأوامر المضمّنة

يسرد `REGISTRY` في `src/services/commands.rs` الأوامر بترتيب عرضها عند فراغ حقل البحث. تأتي العناوين من `locales/en.yml`.

| CommandId | العنوان | متاح عند |
|-----------|-------|----------------|
| `OpenHome` | Home | دائماً |
| `OpenForm` | Form | ميزة `form` |
| `OpenSettings` | Settings | دائماً |
| `OpenNotifications` | Notifications | ميزة `notifications` |
| `OpenDiagnostics` | Diagnostics | ميزة `diagnostics` |
| `OpenAbout` | About | دائماً |
| `OpenSystemControls` | Open system controls | ميزة `system-controls` |
| `ThemeLight` | Light Mode | دائماً |
| `ThemeDark` | Dark Mode | دائماً |
| `StartDemoTask` | Start Demo Task | دائماً |
| `CheckConnectivity` | Check Connectivity | دائماً |
| `CopyDiagnostics` | Copy Diagnostics | وجود واجهة الحافظة |
| `OpenLogsFolder` | Open Logs Folder | وجود فاتح الملفات |
| `OpenConfigFolder` | Open Config Folder | وجود فاتح الملفات |
| `Undo` | Undo | سجل التراجع غير فارغ |
| `Redo` | Redo | سجل الإعادة غير فارغ |
| `Restart` | Restart | Unix أو Windows |
| `OpenMenubarCharts` | Open system charts | ميزة `menubar-charts`، النسخ الأصلية |
| `StartTour` | Start guided tour | ميزة `tutorial` |
| `SignIn` | Sign In | ميزة `sign-in` |
| `SignOut` | Sign Out | ميزة `auth-core` وجلسة مسجلة الدخول |
| `OpenDesktopWidgets` | Open desktop widgets | ميزة `desktop-widgets` |

يفعّل البناء الافتراضي (`standard`) الميزات `form` و`sign-in` و`notifications` و`diagnostics` و`auth-core`. وتضيف الميزة `full` الميزات `system-controls` و`tutorial` و`desktop-widgets` و`menubar-charts`.

## التوفر

تقرر الدالة `availability()` في `src/services/commands.rs` ما إذا كان الصف مفعلاً. يبقى الصف المعطّل في القائمة، وينتهي عنوانه الفرعي بذكر السبب بين قوسين. تتحقق `execute()` من التوفر مجدداً، فلا يُنفَّذ الأمر إذا أصبح غير متاح أثناء فتح المشغّل.

يُبلغ `desktop_actions::snapshot` عن توفر واجهتي الحافظة وفاتح الملفات. وتأتي حالة التراجع والإعادة من `undo_stack`.

## تنفيذ الأوامر

تطابق `execute()` قيمة `CommandId` وتشغّل المعالج المناسب. ترسل أوامر التنقل `AppEventKind::Navigate`. وتبلّغ `desktop_actions` عن أخطاء النسخ والفتح، بينما تكتفي `execute()` بتسجيلها بمستوى `warn`.

## تسجيل أمر جديد

1. أضف تنويعة إلى `CommandId` في `src/services/commands.rs`.
2. أضف `CommandSpec` إلى `REGISTRY`. أضف مفتاحي العنوان والعنوان الفرعي في `locales/en.yml` و`locales/zh-CN.yml`. يحدد الموقع داخل `REGISTRY` ترتيب العرض عند فراغ البحث، لذا احتفظ بالأوامر المترابطة معاً.

   ```rust
   command(CommandId::MyNewCommand, "command_my_new", "command_my_new_subtitle", IconName::Info),
   ```

3. أضف التنويعة إلى `ALL_COMMAND_IDS` في `src/services/commands.test.rs`. يفشل الاختبار إذا اختلف طول القائمة عن `REGISTRY` أو إذا فُقد أمر من أحدهما.
4. أضف فرعاً إلى `availability()`. ضع التنويعة في الفرع المفعّل دائماً فقط إذا كانت تعمل دائماً. يستخدم الأمر المقيّد بميزة `feature_availability(cfg!(feature = "..."), "<reason key>")`. ويستخدم الفحص وقت التشغيل `disabled_reason("<key>", !condition)`.
5. أضف فرعاً إلى `execute()`. يمكن للمعالجات افتراض أن الأمر مفعّل لأن `execute()` تعود مبكراً للأوامر المعطّلة. أبلغ عن الأخطاء عبر الخدمة المالكة كما يفعل `desktop_actions`.

## النافذة المنبثقة

تُضبط إعدادات النافذة في `open_launcher()`:

| الخاصية | القيمة |
|----------|-------|
| الحجم | 620 × 460 بكسل، ثابت |
| الموضع | متمركزة أفقياً على الشاشة الرئيسية، وعلى بُعد 12% من ارتفاع الشاشة من الأعلى. تعود إلى (200، 120) بكسل عند عدم العثور على شاشة. |
| الخلفية | `Blurred` |
| شريط العنوان | لا يوجد |
| قابلة للتحريك | نعم |
| قابلة لتغيير الحجم | لا |

على macOS، تستدعي `LauncherRoot::new` الدالة `LiquidGlass::install` التي تُلحق `NSGlassEffectView` بالنافذة. ولا تفعل الاستدعاء شيئاً إذا لم يوفر نظام التشغيل تلك الفئة.

## البحث

يعمل مكون `Command` من الحزمة مع `filterable(false)`. وتتم التصفية في `ItemFilter` (`src/features/palette/filter.rs`)، الذي تستدعيه `Launcher::refilter()` عند كل تغيير في نص البحث.

- المطابقة تقريبية وغير حساسة لحالة الأحرف.
- لا يُبحث في الوصف إلا إذا لم يتطابق الاسم.
- تحصل الأسماء المطابقة تماماً وبدايات الأسماء وبدايات الكلمات على نقاط إضافية، وتُضرب نقاط الوصف في 0.6. لذلك تتصدر مطابقات الاسم عادةً، لكن مطابقة وصف قوية قد تتفوق على مطابقة اسم ضعيفة.
- يطابق الاستعلام المحتوي على مسافات أيضاً عند إزالة المسافات أو استبدالها بشرطات.
- عند تساوي النقاط يُحافظ على ترتيب السجل.

## لوحة المفاتيح

| المفتاح | السلوك |
|-----|----------|
| Up, Down | تحريك التحديد |
| Enter | تنفيذ الأمر المحدد وإغلاق النافذة. وإذا لم يوجد صف مطابق تُغلق النافذة فقط. |
| Escape | الإغلاق دون تنفيذ أي أمر |

## تخصيص المشغّل

- **الحجم والموضع:** غيّر `window_w` و`window_h` والإزاحة الرأسية `0.12` في `open_launcher()`.
- **البحث:** استبدل خوارزمية التقييم في `ItemFilter`. تستدعيها `Launcher::refilter()`.
- **الصفوف:** ترسم `render_row()` في `src/features/command_palette.rs` الأيقونة والعنوان والعنوان الفرعي وتلميح الاختصار. تعرض صفوف الصفحات التسع الأولى اختصار التنقل الخاص بها بالفعل.
- **أنواع الإجراءات:** أضف تنويعة إلى `LauncherActionKind`، ثم عالجها في اشتراك `LauncherRoot` ضمن `LauncherRoot::new`.

## انظر أيضاً

- [البدء السريع](/ar/docs/getting-started/) لبنية المشروع وإعداده
- [البنية المعمارية](/ar/docs/architecture/) لأنماط GPUI المستخدمة في التطبيق
- [التوجيه والتنقل](/ar/docs/routing/) لكيفية تغيير أوامر التنقل للصفحة النشطة
- [السمات](/ar/docs/themes/) لتبديل السمات وإضافة سمات مخصصة
- [لوحة الأوامر في Rust](/blog/command-palette-rust-tutorial/) لدرس عملي مفصّل
