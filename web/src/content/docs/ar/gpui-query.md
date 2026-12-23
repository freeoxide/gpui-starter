---
title: "gpui-query: جلب البيانات غير المتزامن والتخزين المؤقت في GPUI"
label: "gpui-query"
description: "اجلب البيانات غير المتزامنة وخزّنها مؤقتًا وأعد محاولتها في GPUI عبر gpui-query: use_query والطفرات والاستعلامات اللانهائية وسياسات التخزين المؤقت والإلغاء والاستمرارية."
---

تعرض GPUI بشكل متزامن ولا تحتوي على نظام مدمج لجلب البيانات. تدير حزمة `gpui-query` الكيان والذاكرة المؤقتة وإعادة المحاولة والإلغاء وإعادة الرسم لكل عملية جلب. وأنت توفّر المفتاح ودالة الجلب.

تتّبع الواجهة البرمجية [TanStack Query v5](https://tanstack.com/query)، مع تكييفها مع GPUI وقواعد الملكية في Rust.

## أعلام الميزات

| الميزة | ما توفّره | تعتمد على |
|--------|-----------|-----------|
| `core` | `QueryResource` و`CachePolicy` و`RetryPolicy` وبقية أنواع الحالة | `serde` |
| `client` (افتراضية) | `QueryClient`، سجل عام بدلاء مقسّمة حسب النوع | `core`، GPUI |
| `hook` | `use_query` و`use_mutation` و`use_infinite_query` | `client` |
| `persist` | أنواع الاستمرارية و`QueryClient::persist_with` | `client`، `hook`، `serde_json`، `thiserror` |

فعّل الخطافات (hooks) في `Cargo.toml`:

```toml
[dependencies]
gpui-query = { version = "0.3", features = ["hook"] }
```

يفعّل القالب الحزمة عبر ميزة `query`، والتي تتضمنها `standard`. يستهدف إصدار crates.io (0.3.1) gpui 0.2 بينما يستخدم القالب gpui 0.3، لذلك يرقّع `Cargo.toml` الجذر `gpui-query` إلى المراجعة `fc622eb` من [hmziqagent/gpui-query](https://github.com/hmziqagent/gpui-query). تتضمن تلك المراجعة أيضًا إصلاحات أُضيفت بعد 0.3.1. تصف هذه الصفحة تلك المراجعة. يحتاج أي تطبيق يعمل على gpui 0.3 إلى التصحيح نفسه.

للاطلاع على كود عامل، راجع `src/features/pages/query_playground/`.

## بداية سريعة

سجّل `QueryClient` كمتغير عام في GPUI أثناء إعداد التطبيق. يفعل القالب ذلك في `src/shell/root/app_root/state.rs`.

```rust
cx.set_global(QueryClient::new());
```

استدعِ `use_query` في منشئ المكوّن. تعيد `(Entity<QueryResource<T, E>>, Subscription)`. يجب أن يحقق `T` القيود `Clone + Send + Sync + 'static`. يحتاج `E` إلى القيود نفسها إضافةً إلى `Debug`.

```rust
use gpui_query::{use_query, CachePolicy, QueryOptions, QueryResource, QueryStatus};

struct UserList {
    users: gpui::Entity<QueryResource<Vec<User>, MyError>>,
    _sub: gpui::Subscription,
}

impl UserList {
    fn new(cx: &mut gpui::Context<Self>) -> Self {
        let (users, _sub) = use_query(
            QueryOptions::new("users")
                .cache_policy(CachePolicy::Ttl { ttl_ms: 60_000 }),
            |signal| async move {
                // signal.is_cancelled() lets you abort early
                let response = fetch_users().await?;
                Ok(response)
            },
            cx,
        );
        Self { users, _sub }
    }
}
```

اقرأ الكيان في `render`:

```rust
fn render(&mut self, _window: &mut gpui::Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
    let resource = self.users.read(cx);

    if let Some(users) = resource.data() {
        return div().children(users.iter().map(|u| div().child(u.name.clone())));
    }
    match resource.status() {
        QueryStatus::Failure => div().child(format!("Error: {:?}", resource.error())),
        QueryStatus::Cancelled => div().child("Cancelled"),
        _ => div().child("Loading..."),
    }
}
```

التحقق من `data()` أولًا يُبقي القائمة على الشاشة أثناء إعادة الجلب في الخلفية، عندما تكون الحالة `LoadingWithData`.

احتفظ بـ `Subscription` في حقل. إسقاطها يوقف المراقبة.

تعمل دوال الجلب على منفّذ الواجهة الأمامية لـ GPUI. انقل الأعمال الثقيلة على المعالج إلى مهمة خلفية، وشغّل العملاء الذين يحتاجون Tokio مثل `reqwest` على بيئة تشغيل Tokio.

## الطفرات

تعيد `use_mutation` الزوج `(Entity<MutationResource<V, T, E>>, Subscription)`. استدعِ `mutate` من معالج حدث.

```rust
use gpui_query::hook::{mutate, use_mutation};
use gpui_query::MutationResource;

struct MyView {
    create_user: gpui::Entity<MutationResource<NewUser, User, MyError>>,
    _sub: gpui::Subscription,
}

impl MyView {
    fn new(cx: &mut gpui::Context<Self>) -> Self {
        let (entity, sub) = use_mutation((), cx);
        Self { create_user: entity, _sub: sub }
    }

    fn handle_submit(&mut self, name: String, cx: &mut gpui::Context<Self>) {
        mutate(&self.create_user, NewUser { name }, |vars| async move {
            api_create_user(vars).await
        }, cx);
    }
}
```

استدعاء `mutate` أثناء تحميل الطفرة لا يفعل شيئًا.

تقبل `mutate_with_callbacks` كائن `MutationCallbacks` مبنيًا من `on_success` و`on_error` و`on_settled`. تعمل دوال الاستدعاء مرة واحدة عند النتيجة النهائية بعد إعادة المحاولات.

## الاستعلامات اللانهائية

تخزّن `use_infinite_query` الصفحات المحمّلة في `VecDeque`. تحتفظ بحد أقصى `max_pages` صفحة (الافتراضي 50) وتحذف الأقدم عند تجاوز هذا الحد. تتلقى دالة الجلب آخر صفحة محمّلة، أو `None` للطلب الأول، وتعيد `(page, has_more)`.

```rust
use gpui_query::hook::{fetch_next_page_infinite, use_infinite_query, InfiniteQueryOptions};

let (entity, sub) = use_infinite_query(
    InfiniteQueryOptions::new("posts").max_pages(20),
    |last_page: Option<&Vec<Post>>| {
        let cursor = last_page.and_then(|page| page.last()).map(|post| post.id);
        async move { fetch_posts_page(cursor).await }
    },
    cx,
);
```

استدعِ `fetch_next_page_infinite(&entity, fetcher, cx)` لتحميل الصفحة التالية. تحدد قيمة `bool` في النتيجة قيمة `has_next_page`. تحمّل `fetch_previous_page_infinite` للخلف وتمرّر الصفحة الأولى كمؤشر. تزيل `unbounded_pages()` الحد، فيزداد استهلاك الذاكرة مع كل صفحة محمّلة.

## سياسات التخزين المؤقت

تتحكم `CachePolicy` في متى تُقدَّم البيانات المخزّنة مؤقتًا دون إعادة جلب. القيمة الافتراضية هي `Ttl { ttl_ms: 60_000 }`.

| السياسة | السلوك |
|---------|--------|
| `NoCache` | الجلب دائمًا. تبقى النتيجة الأخيرة قابلة للقراءة على المورد. |
| `Ttl { ttl_ms }` | تقديم البيانات المخزّنة مؤقتًا لمدة `ttl_ms`. إعادة الجلب بعد ذلك. |
| `StaleWhileRevalidate { ttl_ms, stale_ms }` | تقديم البيانات الطازجة لمدة `ttl_ms`. من `ttl_ms` إلى `ttl_ms + stale_ms`، تُقدَّم البيانات القديمة مع إعادة الجلب في الخلفية. بعد ذلك تنتهي صلاحية البيانات. |

## سياسة إعادة المحاولة

تضبط `RetryPolicy` إعادة المحاولة التلقائية عند فشل الجلب.

```rust
use gpui_query::RetryPolicy;

let policy = RetryPolicy::new(3)   // up to 3 retries
    .with_delay(500)               // 500 ms base delay
    .with_exponential_backoff()    // the delay doubles on each attempt
    .with_max_delay(10_000);       // cap at 10 s
```

القيمة الافتراضية هي 3 محاولات إعادة بتراجع أسي، وتأخير أساسي قدره ثانية واحدة، وحد أقصى 30 ثانية. تستخدم `RetryPolicy::new` وحدها تأخيرًا ثابتًا، لذا استدعِ `with_exponential_backoff()` للتراجع الأسي. لا تعيد الطفرات المحاولة افتراضيًا.

## سياسة الطلبات

تتحكم `RequestPolicy` في كيفية تفاعل عمليات الجلب المتزامنة لنفس المفتاح.

- **`LatestWins`** (افتراضية): يلغي الطلب الجديد الطلب الجاري. تُلغى إشارة الطلب المستبدل.
- **`IgnoreWhileLoading`**: تُهمَل الطلبات الجديدة ما دام هناك طلب نشط. مفيدة لمنع إرسال النماذج المكرر.

## مفاتيح الاستعلام

`QueryKey` هي قائمة مقاطع نصية، مثل `["users", "42"]` في TanStack. تشترك النسخ في تخصيص ذاكرة واحد، وتنفذ المفاتيح `Serialize` و`Deserialize`.

```rust
use gpui_query::QueryKey;

let key = QueryKey::from(["users", "42", "posts"]);
assert!(key.starts_with(&QueryKey::from(["users"])));
```

## الإبطال والتحكم بالذاكرة المؤقتة

يحتوي `QueryClient` على العمليات الجماعية من واجهة عميل TanStack. لدى `QueryKeyFilter` ثلاثة متغيرات: `Exact(&key)` و`Prefix(&key)` و`All`.

```rust
use gpui_query::{QueryClient, QueryKey, QueryKeyFilter};

cx.update_global::<QueryClient, _>(|client, cx| {
    // Invalidate every query whose key starts with "users"
    client.invalidate_queries(&QueryKeyFilter::Prefix(&QueryKey::from("users")), cx);

    // Cancel in-flight requests under "temp"
    client.cancel_queries(&QueryKeyFilter::Prefix(&QueryKey::from("temp")), cx);

    // Reset every query to Idle and clear its data
    client.reset_queries(&QueryKeyFilter::All, cx);

    // The data type and error type must be given explicitly
    let users = client.get_query_data::<Vec<User>, MyError>(&QueryKey::from("users"), cx);
    // Replaces the data. Status and timestamp stay as they were.
    client.set_query_data::<Vec<User>, MyError>("users", my_users, cx);

    // Remove unused resources past their GC time
    client.gc(cx);
});
```

## الإلغاء التعاوني

تتلقى كل دالة جلب من `use_query` معامل `QuerySignal`، وهو علم ذري مشترك. عندما تستبدل `LatestWins` طلبًا، تُلغى الإشارة القديمة. افحص الإشارة في عمليات الجلب الطويلة وعد مبكرًا.

```rust
let (entity, sub) = use_query(
    QueryOptions::new("search"),
    |signal| async move {
        let chunk = fetch_chunk().await;
        if signal.is_cancelled() {
            return Err(MyError::Cancelled);
        }
        // continue...
        Ok(data)
    },
    cx,
);
```

## الجلب الإلزامي (Imperative)

لعملية جلب لمرة واحدة خارج مكوّن، مثل مهام بدء التشغيل، استخدم `prepare_fetch_query`. تعيد `None` عندما تُسقط سياسة الطلبات الطلب. وإلا يشغّل المستدعي دالة الجلب ويكمل الطلب.

```rust
let prepared = cx.update_global::<QueryClient, _>(|client, cx| {
    client.prepare_fetch_query::<UserData, MyError>(QueryKey::from(["user", "42"]), cx)
});

if let Some(prepared) = prepared {
    let signal = prepared.signal.clone();
    cx.spawn(async move |_this, cx| {
        let data = fetch_user(42, signal).await;
        cx.update(|cx| match data {
            Ok(data) => prepared.complete_success(data, cx),
            Err(err) => prepared.complete_failure(err, cx),
        })
    })
    .detach();
}
```

تعمل `prepare_prefetch_query(key, cache_policy, request_policy, cx)` بالطريقة نفسها، لكنها تعيد `None` عند إصابة ذاكرة مؤقتة طازجة. يقرأ استدعاء `use_query` لاحق بالمفتاح نفسه البيانات المجلبة مسبقًا.

## الاستمرارية

ابنِ مع ميزة `persist`. هناك مساران:

- تشغّل `QueryClient::persist_with` كائن `Persister`، وهو زوج `load`/`save` غير متزامن فوق `PersistSnapshot`. تحفظ القيم المتغيرة بعد مهلة تأجيل (debounce). سجّل مُسلسِلًا ومُفكّك تسلسل لكل نوع بيانات باستخدام `register_serializer::<T, E>` و`register_deserializer::<T, E>`. تُحفظ فقط موارد `Success` التي لديها مُسلسِل مسجّل.
- تستخدم `QueryClient::persist` و`QueryClient::restore` النوع `QueryPersister`. تخزّن فقط البيانات الوصفية للمدخل (المفتاح ومعرّف النوع والصنف) وليس القيم. استعادة البيانات منها مسؤولية المستدعي، الذي يستدعي `set_query_data` لكل مدخل.

## مرجع الإعدادات

| الخيار | الافتراضي | يُضبط عبر |
|--------|-----------|-----------|
| سياسة التخزين المؤقت | `Ttl { ttl_ms: 60_000 }` | `QueryOptions::cache_policy` |
| سياسة الطلبات | `LatestWins` | `QueryOptions::request_policy` |
| إعادة محاولة الاستعلام | 3 محاولات، تراجع أسي، أساس 1 ثانية، سقف 30 ثانية | `QueryOptions::retry_policy` |
| إعادة محاولة الطفرة | بدون إعادة محاولة | `MutationOptions::retry_policy` |
| وقت جمع القمامة (GC) | 300,000 مللي ثانية (5 دقائق) | `QueryClient::with_gc_time` |
| الحد الأقصى للصفحات | 50 | `InfiniteQueryOptions::max_pages` |

لا يزيل GC موردًا في حالة تحميل أبدًا. تُزال الموارد الخاملة والفاشلة والملغاة بعد وقت GC، وتُزال الناجحة بعد ضعف وقت GC.

يُضبط وقت GC على العميل فقط. تُرفع القيم الأقل من 1,000 مللي ثانية إلى 1,000 مللي ثانية أثناء GC. تعطّل القيمة `0` المسح التلقائي، لكن `client.gc(cx)` يظل يعمل.

تُخزَّن هذه الخيارات دون أثر فعلي: `gc_time` على بنى الخيارات، و`keep_previous`، و`refetch_on_window_focus`، و`refetch_on_reconnect`. إعادة الجلب عند تركيز النافذة وعند إعادة الاتصال غير منفّذة.

## الخطوات التالية

- [البنية](/ar/docs/architecture/) لكيفية عمل الكيانات والمتغيرات العامة والاشتراكات في GPUI
- [الاختبارات](/ar/docs/testing/) لكتابة اختبارات للمكوّنات التي تستخدم خطافات الاستعلام
- [البدء مع GPUI](/blog/getting-started-with-gpui/) لأساسيات إطار العمل
- [بناء تطبيقات سطح المكتب بـ Rust وGPUI](/blog/building-desktop-apps-rust-gpui/) لشرح أوسع للمشروع
