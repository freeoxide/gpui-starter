---
title: "البنية المعمارية لتطبيق GPUI: الحالة والمهام والملكية"
label: البنية المعمارية
description: "قواعد معمارية لتطبيقات GPUI بـ Rust: ملكية الكيانات، والعناصر العامة، والمهام غير المتزامنة، والإلغاء، وحفظ SQLite والأسرار، مع أمثلة من gpui-starter."
---

تسرد هذه الصفحة القواعد المعمارية التي يتبعها gpui-starter وتفاصيل واجهة GPUI البرمجية التي تسبّب أكبر عدد من الأخطاء. يعطي كل قسم القاعدة ومثالًا قصيرًا. للاطلاع على بنية المشروع، ابدأ بـ [دليل البدء](/ar/docs/getting-started/). تم التحقق من تفاصيل الواجهة مقابل `gpui` 0.3.0، وهو الإصدار المثبّت في `Cargo.toml`. المقتطفات التي لا تحتوي على مسار ملف هي أنماط بأسماء أنواع افتراضية.

## طبقات الكود المصدري

كل مجلد تحت `src/` يمثل طبقة. من الأدنى إلى الأعلى: `foundation` و`runtime` و`platform` و`ui` و`persistence` و`state` و`services` و`features` و`gallery` و`shell` و`app`. يستورد الملف فقط من طبقته والطبقات الأدنى منها. ويمكن لأي طبقة استيراد `shell::page` و`shell::route`.

عندما تحتاج طبقة أدنى إلى طبقة أعلى، سجّل معالجًا عند بدء التشغيل في `src/app/init.rs`، كما يفعل `commands::set_handler`. يتحقق `tests/architecture.rs` من عمليات الاستيراد، ويصف `src/CONTEXT.md` كل طبقة.

## حقائق حول واجهة GPUI البرمجية

### قيد السمة Global

```rust
pub trait Global: 'static {}
```

لا يحتاج العنصر العام إلى `Send` أو `Sync`. تستبدل `set_global` العنصر العام وتحذفه `remove_global`، لذا يمكن أن يختفي العنصر العام قبل خروج التطبيق. استخدم `try_global` عندما قد يكون غير موجود: تسبّب `global` و`remove_global` حدوث panic.

### Subscription::detach()

تستهلك `detach()` الكائن `Subscription` وتعيد `()`، لذلك لا يمكن تخزين المقبض بعد ذلك:

```rust
// WRONG: detach() returns (), not Subscription
let s: Subscription = cx.subscribe(&entity, handler).detach();

// CORRECT: store the handle to cancel later; dropping it cancels
self.subs.push(cx.subscribe(&entity, handler));

// CORRECT: detach if the subscription should live as long as the entities
cx.subscribe(&entity, handler).detach();
```

### تختلف قيود observe_global حسب موقع الاستدعاء

| الدالة | القيد على `G` |
|--------|--------------|
| `App::observe_global::<G>` | `G: Global` |
| `Context<T>::observe_global::<G>` | `G: 'static` |

### WeakEntity في المهام غير المتزامنة

استخدم `WeakEntity<T>` داخل الإغلاقات غير المتزامنة التي قد تعيش أطول من الكيان. قد يُبقي `Entity<T>` القوي في مهمة طويلة التشغيل الكيان حيًا بعد إغلاق نافذته. راجع [العمليات غير المتزامنة القابلة للفشل](#العمليات-غير-المتزامنة-القابلة-للفشل).

## مستويات الحالة

| المستوى | معدل التغيير | الآلية | أمثلة |
|------|-------|-----------|----------|
| Hot | سريع ومرئي على الشاشة | `Entity<T>` مملوك للنافذة | مسودة محرر نشطة، حالة طلب جارٍ، صف قائمة محدد |
| Warm | متوسط وعناصر كثيرة | قيم عادية مفهرسة بمعرّفات ذات نوع | كتالوجات العناصر، صفوف الفهرس، بيانات البيئة الوصفية |
| Cold | كبير أو مؤرشف | تخزين على القرص | السجلات، التاريخ المصدَّر، الحمولات الكبيرة |

أنشئ `Entity<T>` فقط للعنصر الذي يحرّره المستخدم. أبقِ كل شيء آخر قيمًا عادية مفهرسة بمعرّف. يحدّ ذلك من عدد الكيانات والاشتراكات المصاحبة لها.

## سياسة الملكية

لا تحتفظ بـ `Vec<Entity<Item>>` كمخزن رئيسي لكتالوج أو قائمة. يجلب كل كيان اشتراكاته ومراقبيه الخاصين.

يتبع gpui-starter التقسيم نفسه للصفحات. تبني `AppRoot::new` عرضًا واحدًا لكل صفحة عند بدء التشغيل وتخزّنها في `HashMap<Page, AnyView>` (`src/shell/root/app_root/state.rs`). أما التعداد `Page` نفسه فهو قيمة عادية.

## ميزانيات الذاكرة

ضع حدًا صريحًا لكل مخزن مؤقت يمكن أن ينمو: أجسام الاستجابات، ومخازن التدفق، وقوائم التاريخ. يضع تاريخ التراجع في محرر الصور حدًا لعدد الإدخالات ولذاكرة البكسلات معًا (`src/features/pages/image_editor/history.rs`):

```rust
pub(crate) const HISTORY_ENTRY_LIMIT: usize = 40;
pub(crate) const HISTORY_PIXEL_BUDGET: usize = 256 * 1024 * 1024;
```

عندما يصل المخزن إلى حده، احذف أقدم الإدخالات أو أبقِ معاينة فقط في الذاكرة، وأبلغ المستخدم أن البيانات اقتُطعت.

## التدفق والضغط العكسي

لا تستدعِ `cx.notify()` لكل رسالة عند الإنتاجية العالية. فذلك يجدول عملية عرض لكل رسالة.

```rust
// WRONG: one notify per message
while let Ok(msg) = rx.recv_async().await {
    weak.update(cx, |this, cx| {
        this.buffer.push(msg);
        cx.notify();
    }).ok();
}

// CORRECT: take everything queued, then notify once
while let Ok(msg) = rx.recv_async().await {
    let mut batch = vec![msg];
    while let Ok(next) = rx.try_recv() {
        batch.push(next);
    }
    let updated = weak.update(cx, |this, cx| {
        this.buffer.extend(batch);
        cx.notify();
    });
    if updated.is_err() {
        break; // entity dropped
    }
}
```

استخدم قنوات محدودة السعة بين قارئ الشبكة ومهمة واجهة المستخدم. يستخدم `src/services/streaming.rs` قناة `flume` بسعة 1024. عند امتلاء مخزن محدود، احذف أقدم الرسائل المرئية، واحصِ الرسائل المسقَطة، وحافظ على استجابة الواجهة. يغطي [دليل الأداء](/ar/docs/performance/) النمط نفسه من جانب العرض.

## نموذج الإلغاء

تحتاج كل عملية جارية إلى:

1. **معرّف عملية**: يسمح للاستجابات المتأخرة بالتعرف على النتائج القديمة وتجاهلها.
2. **مقبض مهمة**: مخزَّن على الكيان المالك. إسقاطه يلغي المهمة.
3. **إلغاء على مستوى البروتوكول**: مقبض إيقاف أو رمز يصل إلى طبقة الشبكة.
4. **حالات دورة حياة متنافية**: مثل `Sending` و`Waiting` و`Completed` و`Cancelled`.

تحقّق من معرّف العملية لاكتشاف النتائج القديمة. `weak` هو `WeakEntity` وتعيد `update` الخاصة به `Result`:

```rust
while let Some(event) = rx.recv().await {
    if weak.update(cx, |this, cx| {
        if this.active_op_id != operation_id { return; } // stale: discard
        this.process(event, cx);
    }).is_err() {
        break; // entity dropped
    }
}
```

يثبت نجاح `weak.update()` أو `weak.upgrade()` فقط أن الكيان ما زال موجودًا. يمكن للكيان أن يعيش أطول من العملية التي كانت تعمل فيه، لذا قارن المعرّف.

## دورة حياة المهام

يحتاج كل `Task<T>` إلى مالك. إسقاط المهمة يلغيها.

```rust
struct MyView {
    inflight: Option<Task<()>>, // assigning a new task cancels the previous one
}

fn start(&mut self, cx: &mut Context<Self>) {
    // Owned by the view: stored, so it runs until replaced or the view is dropped
    self.inflight = Some(cx.spawn(async move |this, cx| { /* ... */ }));

    // Fire and forget
    cx.spawn(async move |this, cx| { /* ... */ }).detach();
}
```

تأخذ `Context<T>::spawn` إغلاقًا غير متزامن يتلقى `WeakEntity<T>` و`&mut AsyncApp`. تُلغى المهمة المخزَّنة في متغير محلي عند عودة الدالة. إذا لم يكن هناك كيان يملك المهمة، استدعِ `.detach()`. راجع [النمط 7 في دليل الأداء](/ar/docs/performance/#النمط-7-دورة-حياة-صريحة-للمهام-غير-المتزامنة).

## حفظ البيانات

استخدم SQLite في وضع WAL للبيانات المهيكلة. يضبط الخلفي التخزيني ذلك عند فتح قاعدة البيانات (`src/services/storage/runtime.rs`):

```rust
conn.execute_batch("PRAGMA journal_mode = WAL;\nPRAGMA busy_timeout = 5000;")?;
```

يُجمَّع خلفي SQLite مع الميزة `storage-sqlite` التي يتضمنها البناء الافتراضي. وبدونها، يستخدم التخزين الخلفي الموجود في الذاكرة في `src/services/storage/memory.rs`، وتُفقد محتوياته عند الإغلاق. الإعدادات منفصلة: يُحفظ `AppConfig` في `src/state/config_store.rs` داخل `state.json` في كل بناء أصلي. تمر تغييرات المخطط عبر الترحيلات في `src/persistence/sqlite/db_migrations.rs`.

أبقِ الحمولات الكبيرة خارج صفوف SQLite. اكتبها كملفات وأشر إليها عبر المعرّف.

## العمليات غير المتزامنة القابلة للفشل

يمكن أن تنتهي مهمة غير متزامنة بعد اختفاء نافذتها أو كيانها. هذا مسار إغلاق طبيعي وليس خطأً. تعيد `WeakEntity::update` القيمة `Result` لهذا السبب. أما `AsyncApp::update` فتعيد قيمة الإغلاق مباشرة.

```rust
cx.spawn(async move |this, cx| {
    let result = do_work().await;
    // Err means the entity is gone: ignore it, do not unwrap
    let _ = this.update(cx, |state, cx| state.on_result(result, cx));
})
.detach();
```

لا تستدعِ `.unwrap()` أو `.expect()` على هذه التحديثات. يسجّل `crates/gpui-auth/src/controller.rs` الخطأ بمستوى debug بدلًا من ذلك.

## الأسرار

لا توضع الأسرار أبدًا في SQLite أو في أي ملف آخر. خزّنها في حلقة مفاتيح نظام التشغيل عبر `secure_storage`. يكتب مخزن رموز المصادقة ملف JSON الخاص به بهذه الطريقة (`src/services/auth.rs`):

```rust
crate::services::secure_storage::set_secret_blocking(KEYRING_SERVICE, provider_id, &json)
```

يُختار خلفي حلقة المفاتيح عبر ميزات Cargo: `apple-native` (macOS)، و`windows-native` (Windows Credential Manager)، و`linux-native` (Linux). على Linux، تستخدم `linux-native` kernel keyutils التي توثق حزمة `keyring` أنها تُمسح عند إعادة التشغيل. الأسرار التي يجب أن تبقى بعد إعادة التشغيل تحتاج إلى خلفي مختلف مثل `linux-native-sync-persistent`، والذي يحتاج أيضًا إلى خدمة Secret Service عاملة. تفحص `secure_storage::initialize` حلقة المفاتيح عند بدء التشغيل وتبلّغ عن النتيجة كقدرة.

يجب على تدفقات التصدير والاستيراد إخفاء الأسرار أو إعادة ربطها صراحةً. لا تسجّل قيم الأسرار في السجلات أبدًا. راجع [وثائق التخزين الآمن](/ar/docs/secure-storage/) للإعداد الكامل.

## المحاكاة الافتراضية للقوائم (Virtualization)

يجب أن تستخدم القوائم الكبيرة المحاكاة الافتراضية التي تعرض الصفوف المرئية فقط. تنمو تكلفة العرض مع عدد العناصر، لذا يبطؤ التمرير والتحديد كلما كبرت القوائم. ينطبق ذلك على قوائم التاريخ والنشاط، والأشجار الكبيرة، وعارضات التدفقات أو الرسائل. يغلّف `src/ui/widgets/virtual_list.rs` الدالة `v_virtual_list` من gpui-component. اختبر باستخدام مجموعة بيانات بأكبر حجم تتوقعه.

## إعادة الدخول إلى الكيانات

لا تحدّث كيانًا من داخل تحديثه الخاص. يتسبّب GPUI بـ panic مع الرسالة `cannot update <type> while it is already being updated`.

```rust
// WRONG: nested update of the same entity panics
entity.update(cx, |this, cx| {
    this.helper(cx); // if helper calls entity.update() on this entity, it panics
});

// CORRECT: change state, then notify
entity.update(cx, |this, cx| {
    this.state = next_state;
    cx.notify();
});
```

أضف اختبارات انحدار لإعادة الدخول وسباقات دورة الحياة. يعرض [دليل الاختبار](/ar/docs/testing/) اختبارات حتمية للكيانات باستخدام `#[gpui_kit::test]`.

## نقاء دالة render()

يجب ألا تستدعي `render()` أبدًا `entity.update()` أو `cx.notify()` أو `cx.subscribe()` أو `cx.observe()` أو `cx.spawn()`. حسب الاستدعاء، يكرر GPUI العمل في كل إطار عرض، أو يبدأ عرضًا آخر، أو يتجاهل طلب الإطار. انقل ذلك العمل إلى معالجات الأحداث أو المهام المولَّدة. راجع [دليل الأداء](/ar/docs/performance/#قائمة-التحقق).

## قائمة القبول

قبل شحن عرض أو مشترك جديد:

- [ ] لا يوجد `Vec<Entity<_>>` كمخزن رئيسي لكتالوج أو قائمة
- [ ] كل مخزن مؤقت يمكن أن ينمو له حد أقصى
- [ ] تُرسل التدفقات عالية الإنتاجية إشعارًا واحدًا لكل دفعة وليس لكل رسالة
- [ ] لكل عملية معرّف، ومقبض `Task` مخزَّن، وحالات متنافية
- [ ] لا يوجد `.unwrap()` أو `.expect()` بعد تحديث كيان أو نافذة أو تطبيق غير متزامن
- [ ] الأسرار في حلقة المفاتيح؛ قاعدة البيانات لا تحتوي على قيم سرية
- [ ] تستخدم القوائم الكبيرة المحاكاة الافتراضية وتُختبر بالحجم المستهدف
- [ ] لا توجد تحديثات متداخلة قابلة للتعديل للكيان نفسه
- [ ] لا تقوم `render()` بتحديث الحالة أو الإشعار أو الاشتراك أو إطلاق المهام
