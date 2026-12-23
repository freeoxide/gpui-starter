---
title: "معالجة الأخطاء في GPUI: الصفحة الاحتياطية وسطح الأخطاء"
label: معالجة الأخطاء
description: "كيف يبلغ gpui-starter عن الأخطاء المعالَجة، ويعرض صفحة احتياطية، وما يحدث عند انهيار (panic) عرض GPUI. حدود الأخطاء لا تلتقط حالات panic."
---

يملك gpui-starter مسارين للأخطاء. يسجّل سطح الأخطاء (error surface) الأخطاء التي يعالجها الكود، مثل فشل طلب شبكة. أما حدود الأخطاء (error boundary) فهي صفحة احتياطية مزوّدة بزر لإعادة التحميل تحل محل الصفحة الحالية.

حدود الأخطاء لا تلتقط حالات `panic`. لا يوجد `catch_unwind` حول عملية التصيير، وحدوث `panic` أثناء تصيير GPUI لأحد العروض ينهي العملية. أعد `Result` وبلّغ عن الخطأ بدلاً من حدوث `panic` داخل `render`. ولمعرفة ما يُحفظ عندما ينهار التطبيق فعلاً، راجع [الإبلاغ عن الأعطال](/ar/docs/crash-reporting/).

## الإبلاغ عن خطأ معالَج

أرسل الأخطاء غير القاتلة إلى سطح الأخطاء في `src/services/error_surface.rs`. تستقبل `report` رسالة، ومستوى خطورة `AppErrorSeverity` (`Warning` أو `Error`)، وفئة، وقائمة إجراءات، وسياق التطبيق. وتعيد `EventId`.

```rust
error_surface::report(
    "Failed to connect to update server",
    AppErrorSeverity::Warning,
    ErrorCategory::Network,
    vec![ErrorAction::Retry, ErrorAction::Dismiss],
    cx,
);
```

- **الفئات:** `Network` و`Storage` و`Rendering` و`Config` و`System`.
- **التخزين:** يبقى أحدث 200 سجل في الذاكرة. ومع `storage-sqlite`، يُكتب كل سجل أيضًا في SQLite (أو OPFS على الويب).
- **العرض:** يعرض شريط الحالة أحدث رسالة. وتعرض صفحة [Diagnostics](/ar/docs/diagnostics/) العدد وأحدث رسالة فقط، لا القائمة الكاملة.
- **الخصوصية:** يُستبدل دليل المستخدم الرئيسي بالرمز `~` في كل رسالة.
- **تقارير الأعطال:** تُضاف كل رسالة إلى الأخطاء الحديثة المرفقة بتقرير العطل.

## عرض الصفحة الاحتياطية

أرسل الإجراء `TriggerRenderError` لاستبدال الصفحة الحالية بالصفحة الاحتياطية. تستخدم صفحة Error Playground هذا الإجراء:

```rust
window.dispatch_action(
    Box::new(TriggerRenderError {
        message: "Could not load this page".to_string(),
    }),
    cx,
);
```

أرسل الإجراء عبر النافذة. لا يعمل `App::dispatch_action` على Windows.

يعالج `AppRoot` الإجراء في `src/shell/root/app_root/render.rs`:

```rust
.on_action(cx.listener(|this, action: &TriggerRenderError, _, cx| {
    this.render_error = true;
    this.error_page = Some(cx.new(|_| RenderErrorPage::new(action.message.clone())));
    cx.notify();
}))
```

تعرض `RenderErrorPage` في `src/features/pages/render_error.rs` عنوانًا مترجمًا، والرسالة، وزر "Reload Page". يرسل الزر الإجراء `ReloadCurrentPage`، الذي يصفر `render_error` و`error_page` ويعيد تصيير الصفحة الأصلية. يؤدي الانتقال إلى صفحة أخرى أيضًا إلى إزالة الصفحة الاحتياطية.

```flow
`TriggerRenderError` dispatched
  `AppRoot` sets `render_error` and `error_page`
  `active_page_view()` returns `RenderErrorPage`

User clicks "Reload Page"
  `ReloadCurrentPage` dispatched
  `render_error = false`, `error_page = None`
  Original page renders again
```

## ما الذي يغطيه حارس التصيير

يضبط `AppRoot::render` راية محلية للخيط أثناء اختيار الصفحة النشطة:

```rust
.child({
    let _render_guard = crate::lifecycle::enter_render_path();
    self.active_page_view(cx)
}),
```

إذا حدث `panic` أثناء تعيين هذه الراية، فإن خطاف الانهيار في `src/services/lifecycle.rs` يسجّل علامة انهيار في التصيير. عندئذٍ ستعرض الاستدعاءة التالية لـ `active_page_view` الصفحة الاحتياطية مع ملخص الـ `panic`.

عمليًا لا يحمي هذا المسار الصفحات لسببين:

- لا تعيد `active_page_view` سوى `AnyView`. يستدعي GPUI دالة `render` الخاصة بالصفحة لاحقًا أثناء التخطيط (layout)، بعد إسقاط الحارس. لذلك لا يضبط حدوث `panic` هناك العلامة.
- لا يُلتقط الـ `panic`، لذا لا يحدث تصيير تالٍ في العادة.

## أين يذهب كل خطأ

| الفشل | ما يحدث |
|-------|---------|
| `Result` من HTTP أو الملفات أو SQLite | يعالجه الكود الخاص بك. بلّغ عنه عبر سطح الأخطاء. |
| `panic` في دالة `render` لعرض | يكتب الخطاف تقرير عطل وتنتهي العملية. |
| `panic` في مهمة Tokio | يكتب الخطاف تقرير عطل. يستمر التطبيق في العمل ولا تُستبدل الصفحة. |

تضم صفحة Error Playground (`src/features/pages/error_playground/`) أزرارًا للصفحة الاحتياطية، وانهيار في الخلفية، وخطأ HTTP، وخطأ نظام ملفات، وانتهاء مهلة.

## موضوعات ذات صلة

- [الإبلاغ عن الأعطال](/ar/docs/crash-reporting/): خطاف panic وملفات التقارير وعلامة العطل والرفع
- [التشخيص](/ar/docs/diagnostics/): الصفحة التي تعرض أحدث خطأ
- [الاختبار](/ar/docs/testing/): اختبارات الوحدة والكيانات لكود GPUI
- [معالجة الأخطاء وحدودها في تطبيقات Rust الرسومية](/blog/rust-desktop-error-boundaries/): مقال التصميم
