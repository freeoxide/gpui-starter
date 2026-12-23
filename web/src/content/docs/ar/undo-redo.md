---
title: "التراجع والإعادة في GPUI: مكدّس بنمط الأوامر"
label: التراجع والإعادة
description: "كيف يسجّل مكدّس التراجع في gpui-starter إجراءات التطبيق ويعكسها ويعيد تشغيلها بلغة Rust، وكيف تستخدمه قائمة تحرير، وكيف تضيف إجراءً قابلاً للتراجع."
---

مكدّس التراجع (`src/services/undo_stack.rs`) هو سجل بنمط الأوامر (command pattern) لإجراءات التطبيق القابلة للعكس. يسجّل اليوم إجراءً واحداً: التبديل بين الوضع الفاتح والداكن. تحتفظ حقول النص بسجل التراجع الخاص بها.

عندما ينفّذ المستخدم إجراءً مسجّلاً، يخزّن المكدّس القيمتين قبل الإجراء وبعده. يخرج التراجع أحدث مدخل، ويطبّق عمليته العكسية، وينقله إلى مكدّس الإعادة. وتفعل الإعادة العكس.

يوجد أمرا Undo وRedo في قائمة Edit وفي لوحة الأوامر. لا يربط التطبيق أي اختصار لوحة مفاتيح بأي منهما. لمعرفة كيفية عمل الكائنات العامة في GPUI، راجع [البنية المعمارية](/ar/docs/architecture/).

## نموذج البيانات

المكدّس هو كائن عام في GPUI باسم `UndoState`.

```rust
#[derive(Clone, Debug, Default)]
pub struct UndoState {
    pub past: Vec<UndoEntry>,
    pub future: Vec<UndoEntry>,
    pub applying: bool,
    pub last_rejected: Option<String>,
}
```

| الحقل | الغرض |
|-------|---------|
| `past` | المدخلات المتاحة للتراجع. العنصر الأخير هو الأحدث. |
| `future` | المدخلات المتاحة للإعادة. العنصر الأخير هو أحدث ما تم التراجع عنه. |
| `applying` | يُضبط أثناء تطبيق تراجع أو إعادة. يتجاهل `record` الاستدعاءات بينما يكون `true`. |
| `last_rejected` | سبب كون المكدّس فارغاً في آخر محاولة تراجع أو إعادة: `"nothing to undo"` أو `"nothing to redo"`. |

كل مدخل:

```rust
#[derive(Clone, Debug)]
pub struct UndoEntry {
    pub label: String,
    pub undo_label: String,
    pub redo_label: String,
    pub created_at: AppTimestamp,
    pub kind: UndoKind,
}
```

- يظهر `label` و`created_at` لأحدث مدخل في `past` على صفحة التشخيص.
- يعيد `can_undo` و`can_redo` الحقلين `undo_label` و`redo_label`. وتعرض القوائم التسميات المترجمة "Undo" و"Redo" بدلاً منهما.
- `kind` هو الحمولة المحددة النوع التي تخبر النظام بكيفية تطبيق العمليتين العكسية والأمامية.

### UndoKind

```rust
#[derive(Clone, Debug)]
pub enum UndoKind {
    ThemeMode { before: ThemeMode, after: ThemeMode },
}
```

يخزّن كل متغير الحالتين معاً، بحيث تتوفر للعمليتين العكسية والأمامية كل البيانات المطلوبة.

## التهيئة

استدعِ `undo_stack::initialize(cx)` عند بدء تشغيل التطبيق كما يفعل `src/app/init.rs`. يثبّت هذا الكائن العام `UndoState` ويعلّم قدرة `undo_stack` بأنها مدعومة ومفعّلة.

## تسجيل إجراء

يسجّل `set_theme_mode` التغيير، بينما لا يسجّله `set_theme_mode_with_record` عند ضبط `record` على `false`.

كلاهما موجود في `src/services/theme.rs`:

```rust
pub fn set_theme_mode(mode: ThemeMode, cx: &mut App) {
    set_theme_mode_with_record(mode, true, cx);
}

pub fn set_theme_mode_with_record(mode: ThemeMode, record: bool, cx: &mut App) {
    let before = cx.theme().mode;
    // why: kit 0.7 change() re-applies the registered theme and refreshes all windows itself.
    gpui_kit::component::Theme::change(mode, None, cx);
    if record {
        crate::undo_stack::record_theme_mode_change(before, mode, cx);
    }
}
```

تستدعي قائمة Appearance وصفحة Settings والأمران `ThemeLight` و`ThemeDark` الدالة `set_theme_mode`، لذا تُسجَّل تغييراتها. لا يُسجَّل اختيار سمة باسمها من قائمة Theme. يطبّق التراجع والإعادة التغيير مع ضبط `record` على `false` لمنع تسجيل التغيير نفسه مجدداً.

لا يفعل `record_theme_mode_change` شيئاً عندما تكون `before == after`، لذا فإن اختيار الوضع الحالي لا يضيف مدخلاً.

يتجاهل `UndoModel::record` الاستدعاء أثناء ضبط `applying`. عدا ذلك يدفع المدخل إلى `past`، ويمسح `future`، ويعيد ضبط `last_rejected`. مسح `future` يعني أن تنفيذ إجراء جديد بعد التراجع يتخلّص من سجل الإعادة.

## التراجع والإعادة

```rust
undo_stack::undo(cx); // returns bool
undo_stack::redo(cx); // returns bool
```

تعيد كلا الدالتين `false` وتضبطان `last_rejected` عندما يكون المكدّس المعني فارغاً. وإلا فإن `undo` يخرج عنصراً من `past`، ويضبط `applying`، ويستدعي `apply_inverse`، ويلغي ضبط `applying`، ويدفع المدخل إلى `future`. ويفعل `redo` المثل باستخدام `apply_forward` و`past`.

```rust
fn apply_inverse(kind: &UndoKind, cx: &mut App) {
    match kind {
        UndoKind::ThemeMode { before, .. } => {
            crate::services::theme::set_theme_mode_with_record(*before, false, cx)
        }
    }
}
```

وتماثله `apply_forward` باستخدام `after`.

## التكامل مع القوائم

تُبنى عناصر قائمة Edit في `src/shell/menus.rs`، وتأتي حالة تفعيلها من `commands::availability`:

```rust
MenuItem::action(
    crate::i18n::localize("menu_edit_undo"),
    ExecuteCommand(CommandId::Undo),
)
.disabled(!commands::availability(CommandId::Undo, cx).enabled),
```

في `src/services/commands.rs`، يقرأ فحص التوفر المكدّس:

```rust
CommandId::Undo => {
    let undo = crate::undo_stack::can_undo(cx);
    CommandAvailability {
        enabled: undo.is_some(),
        disabled_reason: disabled_reason("command_reason_no_undo", undo.is_none()),
    }
}
```

عند فراغ المكدّس، يكون السبب "No undo available" (`locales/en.yml`). ويستخدم Redo المفتاح `command_reason_no_redo`.

ينفّذ اختيار العنصر الدالة `commands::execute`، التي تستدعي `undo_stack::undo(cx)` وتتجاهل النتيجة.

يراقب `menus::init` الكائن `UndoState` ويعيد بناء شريط القوائم عند كل تغيير لتبقى حالات التفعيل محدّثة.

## التكامل مع لوحة الأوامر

Undo وRedo مدخلان في جدول `REGISTRY` داخل `src/services/commands.rs`. يطابق توفرهما القائمة. تُفتح اللوحة عبر `Cmd+K` على macOS و`Ctrl+K` على المنصات الأخرى (`TOGGLE_SEARCH` في `src/services/keys.rs`). راجع [مشغّل الأوامر](/ar/docs/command-launcher/).

لتشغيلهما برمجياً:

```rust
commands::execute(CommandId::Undo, cx);
commands::execute(CommandId::Redo, cx);
```

## قراءة الحالة

```rust
let state = undo_stack::snapshot(cx);

if let Some(label) = undo_stack::can_undo(cx) {
    println!("Can undo: {}", label);
}
if let Some(label) = undo_stack::can_redo(cx) {
    println!("Can redo: {}", label);
}
```

تأخذ الدوال الثلاث `&App`. يستنسخ `snapshot` المكدّسين بالكامل، بينما يستنسخ `can_undo` و`can_redo` تسمية واحدة. تعرض صفحة التشخيص حجمي المكدّسين، وتسمية أحدث مدخل وطابعه الزمني، وحقل `last_rejected`.

## التوسيع بإجراءات جديدة

يحتاج الإجراء الجديد القابل للعكس إلى أربعة تغييرات.

### الخطوة 1: إضافة متغير في UndoKind

في `src/services/undo_stack.rs`:

```rust
#[derive(Clone, Debug)]
pub enum UndoKind {
    ThemeMode { before: ThemeMode, after: ThemeMode },
    LocaleChange { before: String, after: String },
}
```

### الخطوة 2: إضافة دالة تسجيل

اتبع نمط `record_theme_mode_change`. التسميات في هذا الملف نصوص إنجليزية بسيطة لأن القوائم تستخدم تسميات مترجمة بدلاً منها:

```rust
pub fn record_locale_change(before: String, after: String, cx: &mut App) {
    if before == after {
        return;
    }
    let state = cx.default_global::<UndoState>();
    let mut model = UndoModel::from_state(std::mem::take(state));
    model.record(UndoEntry {
        label: "Switch Language".to_string(),
        undo_label: "Undo Language Switch".to_string(),
        redo_label: "Redo Language Switch".to_string(),
        created_at: AppTimestamp::now(),
        kind: UndoKind::LocaleChange { before, after },
    });
    *state = model.into_state();
}
```

### الخطوة 3: معالجة التطبيق والعكس

أضف فرعاً إلى `apply_inverse` يستخدم `before`، وفرعاً إلى `apply_forward` يستخدم `after`. لا يسجّل `set_locale` في `src/services/locale.rs`، لذا يمكن للفرعين استدعاءه:

```rust
UndoKind::LocaleChange { before, .. } => crate::services::locale::set_locale(before, cx),
```

إذا كانت دالة الضبط لديك تسجّل، فإن حارس `applying` يسقط استدعاء `record` المتداخل أثناء التراجع أو الإعادة.

### الخطوة 4: استدعاء دالة التسجيل

في المكان الذي يبدأ فيه الإجراء (معالج قائمة أو زر أو أمر)، اقرأ القيمة القديمة قبل تغييرها:

```rust
let before = current_locale(cx).to_string();
set_locale("zh-CN", cx);
undo_stack::record_locale_change(before, "zh-CN".to_string(), cx);
```

## الاختبارات

يحتوي `src/services/undo_stack.test.rs` على اختبارات `#[test]` عادية لهذه الحالات:

- التسجيل يمسح سجل الإعادة.
- الاستدعاءات التي تتم أثناء ضبط `applying` تُتجاهل.
- تعيد `pop_undo` و`pop_redo` على مكدّس فارغ `None` وتضبطان `last_rejected`.
- التراجع ثم الإعادة يعيد المدخل.

يعمل الاختبار `undo_and_redo_replay_a_recorded_theme_change` في الملف نفسه تحت `#[gpui_kit::test]` ويتحقق من السمة بعد كل خطوة. اختبر المتغيرات الجديدة بالطريقة نفسها. راجع [الاختبارات](/ar/docs/testing/) لإطار الاختبار.

## قيود التصميم

- **لا يوجد حد للحجم.** ينمو `past` و`future` بلا حد. للإجراءات عالية التكرار مثل تحرير النص أو الرسم، أضف حداً أقصى في `UndoModel::record`.
- **مكدّس واحد للتطبيق بالكامل.** لا يوجد نطاق لكل نافذة أو لكل مستند. لتعدد المستندات، اربط المكدّس بمعرّف المستند.
- **تطبيق متزامن.** تعمل `apply_inverse` و`apply_forward` على الخيط الرئيسي. للعمل غير المتزامن، سجّل المدخل بعد اكتمال العمل.
