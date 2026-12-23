---
title: "أداء GPUI: حلقات العرض وnotify واستهلاك المعالج عند الخمول"
label: الأداء
description: "تسعة أنماط تمنع حلقات العرض والعمليات المهدرة واستهلاك المعالج أثناء الخمول في تطبيقات GPUI: الإشعارات المقيّدة، المزامنة المبنية على الأحداث، تجميع التدفقات، وملكية المهام."
---

لإبقاء تطبيق GPUI سريع الاستجابة، اجعل `render()` تقرأ الحالة وتُرجع العناصر فقط، ولا تستدعِ `cx.notify()` إلا عند تغيّر الحالة فعلياً. تطبّق الأنماط التسعة أدناه هذه القاعدة على المدخلات والقوائم والتدفقات والمهام غير المتزامنة.

جرى التحقق من سلوك الواجهات البرمجية مقابل `gpui` 0.3.0 و`gpui-kit` 1.0.0، وهما الإصداران المثبّتان في gpui-starter. المقاطع البرمجية تمثّل أنماطاً بأسماء أنواع افتراضية وليست منسوخة من المستودع.

يشرح مقال [التعمّق في مسار العرض في GPUI](/blog/gpui-rendering-pipeline-deep-dive/) دورة حياة الإطار. ولفهم نموذج الحالة الأوسع الذي تبني عليه هذه الأنماط، راجع دليل [البنية المعمارية](/ar/docs/architecture/) ومقال [شرح نظام الكيانات في GPUI](/blog/gpui-entity-system-explained/).

## القاعدة الأساسية: render() إسقاط نقي للحالة

يجب أن تقرأ `render()` الحالة وتُرجع العناصر فحسب. أي تعديل للحالة داخل `render()` يفشل بإحدى طريقتين:

- **يدخل في حلقة.** تعمل الأحداث والكتابات العامة والمهام المُنشأة داخل `render()` بعد انتهاء الرسم. إذا استدعى معالج بعد ذلك `cx.notify()`، يعيد العرض الرسم، ويشغّل العمل نفسه، ولا يعود إلى حالة الخمول أبداً.
- **لا يُرسم في الوقت المناسب.** لا يجدول GPUI إطاراً جديداً عند استدعاء `cx.notify()` أثناء الرسم لكيان معروض بالفعل في النافذة. وقد يبقى التغيير غير مرئي حتى يُطلِق حدث آخر عملية عرض جديدة.

```rust
// BAD: rebuilds the rows on every render, and any event the table emits can loop
fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    self.table.update(cx, |state, cx| {
        state.set_rows(self.compute_rows());
        state.refresh(cx);
    });
    div()
}

// BETTER: dirty flag fires once per data change, not every render
// Narrow exception: use only when the data needs render context.
// Prefer pushing data from the event handler itself (see Pattern 1).
fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    if self.rows_dirty {
        self.rows_dirty = false; // cleared BEFORE update so re-render won't re-enter
        self.table.update(cx, |state, cx| {
            state.set_rows(self.cached_rows.clone());
            state.refresh(cx);
        });
    }
    div()
}
```

أبقِ هذه الاستدعاءات خارج `render()`:

- `set_value` على حقل إدخال، لأنها تعيد ضبط التحديد وموضع التمرير وسجل التراجع في كل مرة
- `cx.notify()`
- `cx.subscribe()` أو `cx.observe()`
- `cx.spawn()`
- أي `update()` على كيان يرسل أحداثاً

يسجّل كل استدعاء لـ `cx.subscribe()` أو `cx.observe()` اشتراكاً جديداً في كل مرة يُعرض فيها العنصر. إذا خزّنته أو فصلته بـ `detach`، تتراكم ردود النداء. وإذا أسقطته، يُلغى فوراً ولا يفعل شيئاً.

## النمط 1: الأعلام المتسخة (dirty flags) لدفع البيانات مرة واحدة

الطريقة الأنظف هي دفع البيانات مباشرة من معالج الحدث الذي تسبّب في التغيير، دون أي تدخل من `render()`.

```rust
fn on_data_received(&mut self, data: Data, cx: &mut Context<Self>) {
    self.rows = build_rows(&data);
    self.table.update(cx, |t, cx| {
        t.set_rows(self.rows.clone());
        t.refresh(cx);
    });
    cx.notify();
}
```

عندما لا يكون ذلك ممكناً (مثلاً عند الحاجة إلى سياق العرض لحساب البيانات)، استخدم علماً متسخاً (dirty flag). فعّل العلم داخل معالج الحدث، وامسحه في `render()` قبل دفع البيانات.

```rust
struct MyView {
    data_dirty: bool,
    table: Entity<TableState>,
}

// In render: narrow exception; flag cleared before update so re-renders won't re-enter
if std::mem::take(&mut self.data_dirty) {
    self.table.update(cx, |t, cx| {
        t.set_rows(self.rows.clone());
        t.refresh(cx);
    });
}

// In the event handler
fn on_data_received(&mut self, data: Data, cx: &mut Context<Self>) {
    self.rows = build_rows(&data);
    self.data_dirty = true;
    cx.notify();
}
```

التفصيل الأهم هو أن `std::mem::take` تقرأ العلم وتمسحه في خطوة واحدة. مسح العلم قبل التحديث يضمن ألا تعيد إعادة العرض الناتجة عن التحديث الدخول إلى الكتلة نفسها.

## النمط 2: قيّد كل استدعاء لـ notify() ضد التغييرات الوهمية

خارج عملية الرسم، يجدول `cx.notify()` على عرض مرئي إعادة عرض جديدة. استدعه فقط عندما تتغيّر الحالة فعلياً.

```rust
// BAD: re-renders even when value is identical
fn on_something(&mut self, new_val: String, cx: &mut Context<Self>) {
    self.value = new_val;
    cx.notify();
}

// GOOD
fn on_something(&mut self, new_val: String, cx: &mut Context<Self>) {
    if self.value != new_val {
        self.value = new_val;
        cx.notify();
    }
}
```

تنطبق القاعدة نفسها على ردود نداء `cx.observe()` التي تعيد تحميل بيانات خارجية:

```rust
cx.observe(&session, |this, _, cx| {
    let new_catalog = load_catalog();
    if this.catalog != new_catalog {   // equality guard
        this.catalog = new_catalog;
        cx.notify();
    }
})
.detach();
```

يكتسب هذا النمط أهمية خاصة في العروض التي تراقب كيانات من طبقة الحالة الساخنة المذكورة في دليل [البنية المعمارية](/ar/docs/architecture/). إذ قد تُخطر ضغطة مفتاح واحدة في حقل نص عدة كيانات، وبلا قيود تتحوّل كل إشارة إلى إعادة عرض كاملة.

## النمط 3: يجب أن تكون المزامنة ثنائية الاتجاه مبنية على الأحداث

عندما يبقى عنصرا واجهة متزامنين (مثل شريط عنوان URL ومحرر المعاملات)، يجب وضع كل اتجاه في معالج الحدث الخاص به. لا تحصر المزامنة أبداً داخل `render()`.

```rust
// BAD: every render overwrites both inputs
fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    self.sync_inputs_from_model(w, cx); // calls set_value: the cursor and scroll position reset
    div()
}

// GOOD: each direction handled in its own subscription
fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
    let url_input = cx.new(|cx| InputState::new(window, cx));
    let params_editor = cx.new(|cx| ParamsEditor::new(window, cx));
    // Direction 1: url_input → params editor
    let url_sub = cx.subscribe_in(&url_input, window, |this, input, event: &InputEvent, w, cx| {
        if let InputEvent::Change = event {
            let url = input.read(cx).value();
            this.sync_params_from_url(&url, w, cx);
        }
    });
    // Direction 2: params editor → url_input (guarded)
    let params_sub = cx.subscribe_in(&params_editor, window, |this, _, event: &ParamsEvent, w, cx| {
        if let ParamsEvent::Changed = event {
            let new_url = this.build_url_from_params();
            if this.model.url != new_url {
                this.url_input.update(cx, |s, cx| s.set_value(new_url.clone(), w, cx));
                this.model.url = new_url;
            }
        }
    });
    Self {
        model: RequestModel::default(),
        url_input,
        params_editor,
        _subscriptions: vec![url_sub, params_sub],
    }
}
```

في `gpui-kit` 1.0.0، لا ترسل `InputState::set_value` الحدث `InputEvent::Change`، لذا لا يطلق المعالج الثاني المعالج الأول. لكن لا تفترض ذلك في مكوناتك الخاصة؛ قارن القيم قبل الكتابة كما يفعل المعالج الثاني.

عالج السبب الجذري أولاً. فحارس إعادة الدخول يخفي الحلقة فقط بينما تظل المزامنة تعمل داخل `render()`.

## النمط 4: تنظيف الاشتراكات عند إعادة بناء الصفوف

عند إعادة بناء قائمة من الكيانات الفرعية (مثل صفوف محرر أزواج المفتاح والقيمة)، امسح الاشتراكات القديمة أولاً. إذ يبقى كائن `Subscription` المخزّن في الذاكرة بعد زوال صفّه.

```rust
struct MyView {
    rows: Vec<Entity<InputState>>,
    row_subs: Vec<Subscription>, // separate from long-lived subscriptions
}

fn rebuild_rows(&mut self, data: &[Row], window: &mut Window, cx: &mut Context<Self>) {
    self.row_subs.clear(); // drop old Subscription objects first
    self.rows = data.iter().map(|row| {
        let input = cx.new(|cx| InputState::new(window, cx).default_value(row.value.clone()));
        self.row_subs.push(cx.subscribe_in(&input, window, Self::on_row_changed));
        input
    }).collect();
}
```

دون استدعاء `clear()`، تضيف كل إعادة بناء اشتراكاً جديداً لكل صف مع الاحتفاظ بالقديمة. بعد عشر عمليات إعادة بناء لمحرر من 20 صفاً، يبقى 200 اشتراك يشير إلى صفوف لم تعد موجودة في العرض. لمزيد حول هذا الصنف من المشكلات، راجع مقال [أنماط إدارة الذاكرة](/blog/rust-desktop-memory-management/).

## النمط 5: المراقبة بدقة لا على نطاق واسع

راقب الكيان الذي يملك البيانات التي تهمّك فقط. العمل المكلف داخل مراقِب لكيان واسع (مثل عرض أب) يعمل مع كل إشعار، بما في ذلك كل ضغطة مفتاح.

```rust
// BAD: AppRoot observes every RequestTabView, reloads catalog on each keystroke
cx.observe(&request_tab, |this, _, cx| {
    this.catalog = load_workspace_catalog(); // SQLite queries on every keypress
    cx.notify();
})
.detach();

// GOOD: reload catalog only when the workspace tree actually mutated
fn on_request_saved(&mut self, cx: &mut Context<Self>) {
    self.catalog = load_workspace_catalog();
    cx.notify();
}
// Incidental RequestTabView notifications (typing, focus) never touch the catalog
```

إذا اضطررت إلى المراقبة على نطاق واسع، قيّدها بحقل مراجعة (revision) أو معرّف:

```rust
cx.observe(&request_tab, |this, tab, cx| {
    let revision = tab.read(cx).revision();
    if this.last_revision == revision { return; }
    this.last_revision = revision;
    this.catalog = load_workspace_catalog();
    cx.notify();
})
.detach();
```

يرتبط هذا بنموذج الحالة الساخنة/الدافئة/الباردة في دليل [البنية المعمارية](/ar/docs/architecture/). إذا كانت البيانات التي تعيد تحميلها حالة دافئة (فهارس أو بيانات وصفية)، فأعد تحميلها فقط عند تغيّر مصدرها.

## النمط 6: التخزين المؤقت للآثار الجانبية الخارجية في render

الاستدعاءات الخارجية داخل `render()`، مثل تحميل WebView وقراءة الملفات واستدعاءات D-Bus، تعمل في كل مرة يُعرض فيها العنصر. كما أن قراءة الملفات واستدعاءات D-Bus تعطّل خيط الواجهة، لذا انقلها إلى مهمة منفصلة. أما الاستدعاء الذي يجب إبقاؤه في مسار العرض، فخزّن آخر قيمة مطبّقة له وقارنها.

```rust
// BAD: reloads the WebView even when the HTML is identical
fn render_preview(&mut self, cx: &mut Context<Self>) -> Div {
    self.webview.update(cx, |w, _| w.load_html(&self.html)); // every render
    div()
}

// GOOD: cache and compare
fn render_preview(&mut self, cx: &mut Context<Self>) -> Div {
    if self.last_html.as_deref() != Some(&self.html) {
        self.last_html = Some(self.html.clone());
        self.webview.update(cx, |w, _| w.load_html(&self.html));
    }
    div()
}
```

ينطبق المبدأ نفسه على مراقِبي الملفات. أضف تأخيراً (debounce) لرد النداء وتحقق مما إذا كان المحتوى المحمّل يختلف فعلاً عن القيمة المطبّقة حالياً قبل إشعار المراقبين.

## النمط 7: دورة حياة صريحة للمهام غير المتزامنة

يؤدي إسقاط مقبض `Task<T>` إلى إلغاء المهمة بصمت. إما أن تخزّنه على الكيان المالك (للعمليات طويلة الأمد) أو تستدعي `.detach()` (للمهام التي لا يُنتظر ناتجها). لا تدع أي مهمة تخرج عن النطاق عرضياً.

```rust
struct MyView {
    inflight: Option<Task<()>>, // stored → cancels when reassigned or entity drops
}

fn start_op(&mut self, cx: &mut Context<Self>) {
    self.inflight = Some(cx.spawn(async move |this, cx| { /* ... */ }));
    // detach for true fire-and-forget:
    // cx.spawn(async move |this, cx| { /* ... */ }).detach();
}
```

عند استهلاك قناة داخل مهمة مُنشأة، اخرج من الحلقة عند إسقاط الكيان وقيّد المعالجة بـ `operation_id` لتجاهل النتائج القديمة من العمليات الملغاة. المتغير `weak` من نوع `WeakEntity`، وتُرجع دالته `update` خطأً بمجرد زوال الكيان:

```rust
while let Some(event) = rx.recv().await {
    let updated = weak.update(cx, |this, cx| {
        if this.active_id != operation_id { return; } // stale operation guard
        this.process(event, cx);
    });
    if updated.is_err() {
        break; // entity dropped: stop consuming the channel
    }
}
```

لمعالجة أعمق للأنماط غير المتزامنة في GPUI بما في ذلك الضغط العكسي واستراتيجيات الإلغاء، راجع دليل [الأنماط غير المتزامنة](/blog/rust-desktop-async-patterns/).

## النمط 8: تجميع الإشعارات للتدفقات عالية الإنتاجية

يؤدي استدعاء `cx.notify()` لكل رسالة في WebSocket أو استجابة HTTP متدفقة إلى طلب عرض جديد مع كل رسالة واردة. وعند المعدلات المرتفعة، يظل التطبيق يعيد الرسم بلا توقف. أفرغ قائمة الانتظار ثم أرسل إشعاراً واحداً. تعمل المهمة أدناه داخل `cx.spawn(async move |weak, cx| { ... })`، والمتغير `rx` هو مستقبل `flume` محدود السعة.

```rust
// BAD: notify on every message
while let Ok(msg) = rx.recv_async().await {
    weak.update(cx, |this, cx| {
        this.messages.push_back(msg);
        cx.notify();
    }).ok();
}

// GOOD: take everything queued, then notify once
while let Ok(msg) = rx.recv_async().await {
    let mut batch = vec![msg];
    while let Ok(next) = rx.try_recv() {
        batch.push(next);
    }
    let updated = weak.update(cx, |this, cx| {
        this.messages.extend(batch);
        while this.messages.len() > MAX_MESSAGES {
            this.messages.pop_front();
        }
        cx.notify();
    });
    if updated.is_err() {
        break; // entity dropped
    }
}
```

المتغير `messages` هو `VecDeque` بحد أقصى حتى لا تنمو الذاكرة أثناء الجلسات الطويلة. يحتوي `src/services/streaming.rs` على تدفق رموز عبر قناة محدودة السعة، ويُشعر مرة واحدة لكل رمز، لذا اجمعه عند التعامل مع التدفقات السريعة.

## النمط 9: تجنّب إعادة الدخول إلى الكيان نفسه

لا تستدعِ `update()` على كيان من داخل إغلاق التحديث الخاص به. ينهار GPUI برسالة `cannot update <type> while it is already being updated`.

```rust
// BAD: calls entity.update() on self from within self's update closure
fn do_work(&mut self, cx: &mut Context<Self>) {
    self.helper(cx); // panics if helper calls cx.entity().update(...)
}

// GOOD: change state directly, then notify
fn do_work(&mut self, cx: &mut Context<Self>) {
    self.state = next_state;
    cx.notify(); // render will observe the new state; no re-entrant update needed
}
```

إذا وجدت نفسك بحاجة إلى استدعاء `entity.update()` من داخل `entity.update()` أخرى على الكيان نفسه، فأعد هيكلة الشيفرة بحيث يحدث تغيير الحالة مباشرة ويلتقطه العرض. يغطي دليل [إدارة الحالة](/blog/state-management-gpui-entities/) أنماط الوصول إلى الكيانات بمزيد من التفصيل.

## قائمة التحقق

تحقق من كل بند قبل شحن عرض أو اشتراك جديد:

- لا تحتوي `render()` على `entity.update()` أو `cx.notify()` أو `cx.subscribe()` أو `cx.observe()` أو `cx.spawn()` أو عمليات إدخال وإخراج خارجية
- كل استدعاء لـ `cx.notify()` يعمل فقط بعد تغيير فعلي
- تعتمد المزامنة ثنائية الاتجاه على معالجات الأحداث لا على `render()`
- تستدعي دوال إعادة بناء الصفوف `row_subs.clear()` قبل إنشاء صفوف جديدة
- تقرأ المراقِبات من أضيق كيان يحمل البيانات المتغيرة فقط
- الآثار الجانبية الخارجية (WebView، الملفات، قاعدة البيانات) مخزّنة مؤقتاً وتُقارن قبل إعادة التطبيق
- التدفقات عالية الإنتاجية تُجمّع في مخزن مؤقت محدود وتستدعي `cx.notify()` مرة واحدة لكل دفعة
- كل `Task<T>` إما مخزّن في حقل كيان أو مفصول صراحةً بـ `.detach()`
- المهام غير المتزامنة تنفذ `break` عند خطأ إسقاط الكيان وتفحص `operation_id` لتجاهل النتائج القديمة
- لا توجد تحديثات متداخلة قابلة للتعديل على الكيان نفسه ضمن مسار تحديث واحد
