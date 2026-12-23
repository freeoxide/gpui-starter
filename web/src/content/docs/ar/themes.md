---
title: "سمات GPUI: تنسيق JSON والتبديل وإعادة التحميل الفوري"
label: السمات
description: "إضافة السمات وتبديلها في تطبيق GPUI باستخدام gpui-starter: تنسيق JSON للسمة، 40 تنويعة مضمّنة في 24 ملفاً، إجراءات SwitchTheme، وإعادة التحميل الفوري."
---

## كيف تعمل السمات

لإضافة سمة إلى gpui-starter، ضع ملف JSON في المجلد `themes/`. ستظهر في قائمة Theme الفرعية ضمن قائمة التطبيق باسمها (`name`). تُحمَّل السمات عبر `ThemeRegistry` من `gpui-kit`. عند بدء التشغيل، يقوم `src/app/init.rs` بما يلي:

1. تسجيل السمات المضمّنة في الملف التنفيذي.
2. تطبيق السمة المحفوظ اسمها في ملف الإعدادات.
3. في نسخ التطوير فقط، مراقبة `themes/` وإعادة تحميل الملفات عند تغيّرها.

تستخدم النسخ المنشورة ونسخ wasm المجموعة المضمّنة فقط، لذا تتطلب تعديلات السمات إعادة بناء التطبيق هناك.

## عائلات السمات المضمّنة

يضم المجلد `themes/` 24 ملف JSON. وتحتوي هذه الملفات على 40 تنويعة، لأن بعض الملفات يعرّف أكثر من تنويعة واحدة. يضيف `gpui-kit` تنويعتين أخريين: Default Light وDefault Dark. وتبقى Default Light نشطة حتى يختار المستخدم سمة أخرى.

لتبديل السمة من الشيفرة البرمجية، استخدم الاسم الدقيق للتنويعة. تبدأ تنويعات Catppuccin الأربع بالبادئة `Catppuccin`، مثل `Catppuccin Mocha`.

| العائلة | التنويعات | الوضع |
|--------|----------|------|
| Adventure | Adventure, Adventure Time | داكن |
| Alduin | Alduin | داكن |
| Asciinema | Asciinema | داكن |
| Ayu | Ayu Light, Ayu Dark | الاثنان |
| Catppuccin | Latte, Frappe, Macchiato, Mocha | فاتح + داكن |
| Crush | Crush Light, Crush Dark | الاثنان |
| Everforest | Everforest Light, Everforest Dark | الاثنان |
| Fahrenheit | Fahrenheit | داكن |
| Flexoki | Flexoki Light, Flexoki Dark | الاثنان |
| Gruvbox | Gruvbox Light, Gruvbox Dark | الاثنان |
| Harper | Harper | داكن |
| High Contrast | High Contrast Light, High Contrast Dark | الاثنان |
| Hybrid | Hybrid Light, Hybrid Dark | الاثنان |
| Jellybeans | Jellybeans | داكن |
| Kibble | Kibble | داكن |
| macOS Classic | macOS Classic Light, macOS Classic Dark | الاثنان |
| Matrix | Matrix | داكن |
| Mellifluous | Mellifluous Light, Mellifluous Dark | الاثنان |
| Molokai | Molokai Light, Molokai Dark | الاثنان |
| Solarized | Solarized Light, Solarized Dark | الاثنان |
| Spaceduck | Spaceduck | داكن |
| Tokyo Night | Tokyo Night, Tokyo Storm, Tokyo Moon | داكن |
| Twilight | Twilight | داكن |

اختر سمة من قائمة التطبيق (القائمة الفرعية Theme)، أو أرسل الإجراء `SwitchTheme` الموضح أدناه.

## بنية ملف JSON للسمة

يعرّف كل ملف مجموعة سمات. وتحتوي المصفوفة `themes` على تنويعاتها.

```json
{
  "name": "My Theme Family",
  "author": "Your Name",
  "url": "https://github.com/you/my-theme",
  "$schema": "https://github.com/longbridge/gpui-kit/raw/refs/heads/main/.theme-schema.json",
  "themes": [
    {
      "name": "My Theme Dark",
      "mode": "dark",
      "colors": {
        "background": "#1a1b26",
        "foreground": "#c0caf5",
        "primary.background": "#7aa2f7",
        "primary.foreground": "#1a1b26",
        "border": "#292e42",
        "popover.background": "#292e42",
        "title_bar.background": "#161720",
        "title_bar.border": "#292e42",
        "muted.foreground": "#565f89",
        "base.red": "#f7768e",
        "base.green": "#9ece6a",
        "base.yellow": "#e0af68",
        "base.blue": "#7aa2f7",
        "base.cyan": "#7dcfff"
      },
      "highlight": {
        "editor.foreground": "#c0caf5",
        "editor.background": "#1a1b26",
        "syntax": {
          "keyword": { "color": "#f7768e" },
          "string": { "color": "#9ece6a" },
          "function": { "color": "#7aa2f7" },
          "comment": { "color": "#565f89", "font_style": "italic" }
        }
      }
    }
  ]
}
```

يحدد القسم `colors` لوحة ألوان المكونات: الخلفيات، الحدود، الألوان المميزة، وألوان الحالة. ويحدد القسم `highlight` ألوان تلوين الشيفرة والمحرر. ويوفر السطر `$schema` الإكمال التلقائي والتحقق من الصحة في المحررات التي تدعم مخططات JSON، مثل VS Code.

للاطلاع على مثال كامل، اقرأ `themes/tokyonight.json`. إذ يعرّف ثلاث تنويعات: Tokyo Night وTokyo Storm وTokyo Moon.

## إضافة سمة مخصصة

1. انسخ ملفاً موجوداً إلى `themes/`:

```bash
cp themes/tokyonight.json themes/my-theme.json
```

2. غيّر الحقول `name` و`author` و`url`. امنح كل تنويعة اسماً (`name`) جديداً، واضبط `mode` والألوان ورموز التلوين (`highlight`).
3. احفظ الملف. في نسخة التطوير يعيد التطبيق تحميله. أما في النسخة المنشورة فأعد البناء لتضمينه.

يجب أن تكون أسماء التنويعات فريدة عبر جميع الملفات. يبحث السجل عن السمات بالاسم ويتجاهل السمة الثانية التي تحمل الاسم نفسه.

## إعادة التحميل الفوري

تعمل إعادة التحميل الفوري في نسخ التطوير فقط. لا يبدأ المراقب إلا عندما يكون المجلد `themes/` موجوداً ضمن `CARGO_MANIFEST_DIR`، لأن المراقب ينشئ المجلدات المفقودة. هذا هو الإعداد في `src/app/init.rs`:

```rust
#[cfg(not(target_family = "wasm"))]
{
    let themes_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("themes");
    if themes_dir.exists() {
        let _ = gpui_kit::component::ThemeRegistry::watch_dir(
            themes_dir,
            cx,
            crate::services::theme::register_embedded_themes,
        );

        cx.observe_global::<gpui_kit::component::ThemeRegistry>(|cx| {
            crate::services::theme::ensure_embedded_themes(cx);
        })
        .detach();
    }
}
```

عند تغيّر أي ملف، يعيد السجل التحميل من `themes/`. يتخطى الملفات التي تحتوي على JSON غير صالح ويسجل خطأً. وإذا تغيّر ملف السمة النشطة، يطبّق السجل الألوان الجديدة على التطبيق قيد التشغيل. يستعيد المراقب أعلاه أي سمة مضمّنة أسقطتها عملية إعادة التحميل.

## تبديل السمات أثناء التشغيل

### التبديل إلى سمة مسماة

أرسل الإجراء `SwitchTheme` بالاسم الدقيق (`name`) من ملف JSON:

```rust
use crate::services::actions::SwitchTheme;
use gpui_kit::SharedString;

cx.dispatch_action(&SwitchTheme(SharedString::from("Tokyo Night")));
```

داخل معالج نافذة، استخدم `window.dispatch_action(Box::new(SwitchTheme("Tokyo Night".into())), cx)`. يفعل `src/features/pages/render_error.rs` الشيء نفسه ويشير إلى أن `App::dispatch_action` يفشل على Windows.

يبحث المعالج في `src/app/init.rs` عن الاسم في السجل ويطبّقه. لا يفعل الاسم غير المعروف شيئاً:

```rust
cx.on_action(|switch: &SwitchTheme, cx| {
    if let Some(config) = gpui_kit::component::ThemeRegistry::global(cx)
        .themes()
        .get(&switch.0)
        .cloned()
    {
        gpui_kit::component::Theme::update(cx, |theme| theme.apply_config(&config));
    }
});
```

### الوضع الفاتح والداكن

أرسل الإجراء `SwitchThemeMode` بقيمة `ThemeMode::Light` أو `ThemeMode::Dark`:

```rust
use crate::services::actions::SwitchThemeMode;
use gpui_kit::component::ThemeMode;

cx.dispatch_action(&SwitchThemeMode(ThemeMode::Dark));
```

تمر تغييرات الوضع عبر `set_theme_mode` في `src/services/theme.rs`، التي تسجلها في [مكدس التراجع](/ar/docs/undo-redo/). لا يُسجَّل `SwitchTheme` في المكدس. توفر القائمة الفرعية Appearance الخيارين نفسيهما، بينما توجد أسماء السمات في القائمة الفرعية Theme. تُبنى القائمتان في `src/shell/menus.rs`.

## حفظ السمة

عند كل تغيير للسمة أو شريط التمرير، يكتب التطبيق اسم السمة ووضع شريط التمرير في `state.json` داخل مجلد الإعدادات. تُؤجَّل الكتابة بمقدار 300 مللي ثانية لتجميع التغييرات المتتالية. يحتوي الملف على إعدادات أخرى أيضاً. ويخزن إدخال السمة اسمها (`name`)، مثل `"theme": "Tokyo Night"`.

عند بدء التشغيل يُبحث عن الاسم المحفوظ في السجل ويُطبَّق. وإذا لم توجد سمة بهذا الاسم، يحتفظ التطبيق بسمته الافتراضية.

## كتابة واجهة متوافقة مع السمات

اقرأ الألوان من `cx.theme()` بدلاً من تثبيتها في الشيفرة. أسماء الرموز مثل `background` و`foreground` و`border` هي حقول على السمة. وتتحدث المكونات التي تقرأها تلقائياً عند تبديل المستخدم للسمة.

```rust
use gpui_kit::component::ActiveTheme;

fn render_my_panel(cx: &mut Context<MyView>) -> impl IntoElement {
    div()
        .bg(cx.theme().background)
        .text_color(cx.theme().foreground)
        .border_1()
        .border_color(cx.theme().border)
        .p_4()
        .child("Theme-aware content")
}
```

## مواضيع ذات صلة

- [مشغّل الأوامر](/ar/docs/command-launcher/): أوامر الوضع الفاتح والداكن.
- [دليل نظام السمات](/blog/theme-system-gpui-tutorial/): كيف يحمّل السجل السمات ويطبّقها ويعيد تحميلها.
