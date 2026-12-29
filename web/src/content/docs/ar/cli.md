---
title: "gpui-starter: مولّد مشاريع GPUI"
label: مولّد المشاريع
description: "أنشئ مشروع سطح مكتب بـ Rust وGPUI باستخدام gpui-starter. ثبّته، واختر إعدادًا مسبقًا، وأضف الوحدات أو أزلها، وتعرّف على كيفية حمايته لتعديلاتك."
---

يكتب مولّد المشاريع `gpui-starter` مشروعًا جديدًا انطلاقًا من الكود المصدري للقالب. تختار إعدادًا مسبقًا وأي وحدات إضافية، فينسخ فقط ملفاتها واعتمادياتها ومفاتيح ترجمتها وصفحاتها.

## تثبيت المولّد

لا تحتاج الملفات التنفيذية الجاهزة إلى Rust لتثبيتها، وتغطي macOS وLinux وWindows على معماريتي x86_64 وARM64. المشروع المولّد مكتوب بـ Rust، لذا يحتاج بناؤه إلى سلسلة الأدوات المذكورة في [دليل البدء](/ar/docs/getting-started/).

### cargo-binstall

يقوم بتنزيل الملف التنفيذي الجاهز. يحتاج إلى [cargo-binstall](https://github.com/cargo-bins/cargo-binstall).

```bash
cargo binstall gpui-starter
```

للتحديث، شغّل الأمر نفسه.

### npm

ينشئ `my-app` باستخدام الملف التنفيذي الجاهز. يحتاج إلى Node.js 18 أو أحدث.

```bash
npx gpui-starter@latest new my-app
```

يجلب `@latest` أحدث إصدار في كل تشغيل. لا يضيف `npx` الأمر `gpui-starter` إلى `PATH`، لذا شغّل الأوامر الأخرى بصيغة `npx gpui-starter@latest <command>`. لتثبيت الأمر، شغّل `npm install -g gpui-starter`.

### Bun

```bash
bun install -g gpui-starter
```

يحتاج الأمر المثبّت إلى Node.js 18 أو أحدث. بدون Node.js، شغّل `bunx --bun gpui-starter@latest new my-app`. للتحديث، أعد تشغيل أمر التثبيت.

### سكربت Shell (macOS وLinux)

```bash
curl -fsSL https://gpui-starter.freeoxide.com/install.sh | sh
```

يثبّت في `~/.local/bin`. للتحديث، أعد تشغيل السكربت.

### PowerShell (Windows)

```powershell
irm https://gpui-starter.freeoxide.com/install.ps1 | iex
```

يثبّت في `%LOCALAPPDATA%\Programs\gpui-starter-cli`. للتحديث، أعد تشغيل السكربت.

### cargo install

يبني من الكود المصدري، لذا يحتاج إلى Rust. على Linux، ثبّت `clang` و`libgtk-4-dev` أولًا.

```bash
cargo install gpui-starter --locked
```

للتحديث، شغّل الأمر نفسه.

### ما يحتويه الملف التنفيذي

الكود المصدري للقالب مدمج داخل الملف التنفيذي، لذا لا يحتاج توليد مشروع إلى اتصال بالشبكة أو استنساخ. لا يزال أول تشغيل لـ `cargo run` في المشروع ينزّل اعتمادياته.

من نسخة مستنسخة:

```bash
cargo run --manifest-path tools/cli/Cargo.toml -p gpui-starter -- new my-app
```

## إنشاء مشروع

```bash
gpui-starter new my-app --preset minimal --features music,canvas
cd my-app
cargo run
```

يُكتب المشروع في `./my-app`. يرفض `new` المجلدات غير الفارغة. يحدد `--project DIR` مجلد هدف آخر.

سلسلة الأدوات وحزم النظام مدرجة في [دليل البدء](/ar/docs/getting-started/).

| الإعداد المسبق | الوحدات | الصفحات |
|--------|---------|-------|
| `minimal` | 5 | 4: Home وSettings وAbout وError Playground |
| `standard` (افتراضي) | 16 | 9 |
| `full` | 41 | 25 |

يقبل `--features` معرّفات الوحدات مفصولة بفواصل. وتُضمَّن تلقائيًا الوحدات التي يعتمد عليها أي اختيار. يتضمن الإعداد `minimal` اللغة الإنجليزية فقط. أضف `locale-zh` للحصول على الصينية المبسطة.

## إضافة الوحدات وإزالتها

شغّل هذه الأوامر داخل مشروع مولّد:

```bash
gpui-starter list
gpui-starter add music canvas
gpui-starter remove music
gpui-starter status
```

- يسحب `add` الوحدات المطلوبة تلقائيًا.
- يرفض `remove` الإزالة ما دامت وحدة باقية محدّدة تعتمد على الوحدة التي تريد إزالتها. مرّر `--with-dependents` لإزالة تلك الوحدات أيضًا.
- لا يمكن إزالة الوحدات الأساسية.
- يعيد `regen` كتابة المشروع من قائمة الوحدات المحفوظة، باستخدام الكود المصدري المدمج في المولّد المثبّت. لجلب التغييرات الحديثة، [حدّث المولّد](#تثبيت-المولّد)، أو مرّر `--source PATH` لاستخدام نسخة محلية. داخل نسخة مستنسخة من gpui-starter، يستخدم المولّد مصدر تلك النسخة.

## كيف يحمي المولّد تعديلاتك

يخزّن المولّد تجزئة SHA-256 للملفات التي يولّدها في `.gpui-starter.json`. ملف `Cargo.lock` يخصك ولا يُتتبَّع. إذا كان أحد الأوامر سيكتب أو يحذف ملفًا عدّلته، يتوقف برمز خروج 3 ولا يغيّر شيئًا. ينطبق رمز الخروج 3 أيضًا على الملفات المتتبَّعة المفقودة أو الروابط الرمزية أو الملفات غير القابلة للقراءة. يتجاهل `--force` تعديلاتك على تلك الملفات.

استخدم `--dry-run` لمعاينة أي تغيير. يطلب الأمر الذي يكتب تأكيدًا في الطرفية. بدون طرفية، أو مع `--json`، مرّر `--yes` أو `--dry-run`؛ وإلا يخرج الأمر برمز 2.

للاستخدام في سكربت أو مع وكيل برمجة:

```bash
gpui-starter add music --project my-app --dry-run --json
gpui-starter add music --project my-app --yes
```

## تطبيق سطح المكتب

يمتلك المولّد تطبيق سطح مكتب. يتطلب macOS 14، أو Windows 10 (1809)، أو Linux مع GTK 4.14 (Ubuntu 24.04) أو أحدث:

```bash
gpui-starter app
```

يطلب اسمًا ومجلدًا وإعدادًا مسبقًا ووحدات، ثم ينشئ المشروع. شغّله داخل مشروع مولّد لتغيير وحدات ذلك المشروع.

## المنتقي التفاعلي

شغّل المولّد بدون وسائط لفتح المنتقي:

```bash
gpui-starter
```

يُسمّى المشروع الجديد `my-app` ما لم تختر اسمًا:

```bash
gpui-starter wizard my-app
```

يبدأ المشروع الجديد باسمه ومعرّف الحزمة والأيقونة، وينقلك Enter إلى قائمة الوحدات. في القائمة تنقل مفاتيح الأسهم، ويبدّل Space الوحدة، ويطبّق Enter بدون سؤال إضافي، ويخرج `q` أو Esc. في بناء `--no-default-features`، يخرج `wizard` برمز 2.

يغطي [المرجع الكامل](https://github.com/freeoxide/gpui-starter/blob/master/docs/cli.md) كل علم ومخرجات JSON ورمز خروج. ويسرد [جدول الوحدات](https://github.com/freeoxide/gpui-starter/blob/master/docs/features.md) ما تحتويه كل وحدة.
