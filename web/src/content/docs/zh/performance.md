---
title: "GPUI 性能：渲染循环、notify 与空闲 CPU"
label: 性能
description: "防止 GPUI 应用出现渲染循环、无效渲染和空闲 CPU 占用的九种模式：守卫 notify、事件驱动同步、流批处理与任务所有权。"
---

要让 GPUI 应用保持流畅响应，核心原则是让 `render()` 只读取状态并返回元素，并且仅在状态真正变化时调用 `cx.notify()`。下面的九种模式将该规则应用到输入框、列表、数据流和异步任务中。

文中 API 行为已对照 gpui-starter 固定的版本 `gpui` 0.3.0 和 `gpui-kit` 1.0.0 核实。代码片段仅演示模式，使用了虚构的类型名，并非仓库源码。

[GPUI 渲染管线深度解析](/blog/gpui-rendering-pipeline-deep-dive/)解释了帧生命周期。更完整的状态模型见[架构指南](/zh/docs/architecture/)和 [GPUI 实体系统详解](/blog/gpui-entity-system-explained/)。

## 核心规则：render() 是状态的纯投影

`render()` 必须只读取状态并返回元素，不做其他任何事。在 `render()` 中修改状态会产生以下两种问题之一：

- **导致死循环。** 在 `render()` 中发起的事件、全局写入和派生任务会在绘制结束后运行。如果处理函数随后调用 `cx.notify()`，视图就会再次渲染并重复同样工作，永远无法进入空闲状态。
- **无法及时绘制。** 对于窗口已经显示的实体，在绘制期间调用 `cx.notify()` 时 GPUI 不会调度新帧。变化可能一直不可见，直到其他因素触发重绘。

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

请避免在 `render()` 中出现以下调用：

- 对输入框调用 `set_value`（每次都会重置选区、滚动位置和撤销历史）
- `cx.notify()`
- `cx.subscribe()` 或 `cx.observe()`
- `cx.spawn()`
- 任何会发出事件的实体 `update()`

每次调用 `cx.subscribe()` 或 `cx.observe()` 都会在渲染时注册一个新订阅。若保存或 detach 它，回调会不断堆积；若直接丢弃，它会立即被取消而什么也不做。

## 模式 1：用脏标记（dirty flag）进行一次性数据推送

最干净的做法是直接在引发变化的事件处理器中推送数据，完全不让 `render()` 介入。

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

当确实无法做到这一点（例如数据必须依赖渲染上下文计算）时，可以使用脏标记。在事件处理器中置位，在 `render()` 中推送前清除。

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

关键细节是 `std::mem::take` 会在一步内完成读取与清零。在执行更新之前清除标记，可确保更新触发的重绘不会重入该分支。

## 模式 2：为每个 notify() 加上无变化守卫

在绘制之外，对可见视图调用 `cx.notify()` 会调度一次重绘。仅在状态确实变化时才调用它。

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

同样的规则也适用于重新加载外部数据的 `cx.observe()` 回调：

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

该模式在监听[架构指南](/zh/docs/architecture/)中热状态层（hot state）实体的视图中尤为重要。文本输入框的一次按键可能通知多个实体，没有守卫的话，每次通知都会变成一次完整重绘。

## 模式 3：双向同步必须由事件驱动

当两个 UI 元素保持同步（例如 URL 输入框和参数编辑器）时，每个方向都应放在各自的事件处理器中，绝不要在 `render()` 中集中同步。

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

在 `gpui-kit` 1.0.0 中，`InputState::set_value` 不会发出 `InputEvent::Change`，因此第二个处理器不会触发第一个。但不要假设自定义组件也有同样行为，请像第二个处理器一样在写入前比较值。

请先修复根因。重入守卫只会掩盖循环，而同步仍然在 `render()` 中执行。

## 模式 4：重建行时清理旧订阅

重建子实体列表（例如键值对编辑器的行）时，先清空旧订阅。已保存的 `Subscription` 在对应的行移除后仍会留在内存中。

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

如果不调用 `clear()`，每次重建都会为每行新增一个订阅并保留旧订阅。对一个 20 行的编辑器重建 10 次后，就会有 200 个订阅指向早已不在视图中的行。更多相关内容见[内存管理模式](/blog/rust-desktop-memory-management/)。

## 模式 5：精准监听而非宽泛监听

只监听真正拥有你所关心数据的实体。如果在宽泛的实体（如父视图）的监听器中执行昂贵操作，每次通知（包括每次按键）都会触发它。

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

如果必须进行宽泛监听，请使用版本号（revision）或标识字段做守卫：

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

这与[架构指南](/zh/docs/architecture/)中的热/温/冷状态模型相对应。如果要重新加载的是温状态（目录、索引、元数据），只在数据源变化时重载。

## 模式 6：缓存 render 中的外部副作用

`render()` 中的外部调用（如 WebView 加载、文件读取、D-Bus 调用）会在每次渲染时执行。文件读取和 D-Bus 调用还会阻塞 UI 线程，应移到任务中。对于必须留在渲染路径里的调用，请缓存上一次应用的值。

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

同样的原则也适用于文件监听器。对回调做防抖（debounce），并在通知观察者前检查加载的内容是否与当前应用的值不同。

## 模式 7：显式管理异步任务生命周期

直接丢弃 `Task<T>` 句柄会静默取消该任务。要么将它保存在所属实体上（用于长生命周期操作），要么调用 `.detach()`（用于真正的发后即忘）。绝不要让任务意外超出作用域。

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

在派生任务中消费通道时，实体释放后要跳出循环，并用 `operation_id` 守卫以丢弃已取消操作的过期结果。`weak` 是 `WeakEntity`，一旦实体被释放，其 `update` 会返回错误：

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

关于 GPUI 异步模式（包括背压和取消策略）的更深入讨论，见[异步模式指南](/blog/rust-desktop-async-patterns/)。

## 模式 8：对高吞吐流进行批处理 notify

在 WebSocket 或流式 HTTP 响应中每收到一条消息就调用 `cx.notify()`，会导致窗口持续不断重绘。应排空队列后只通知一次。下面的任务运行在 `cx.spawn(async move |weak, cx| { ... })` 中，`rx` 是一个有界的 `flume` 接收端。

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

`messages` 是一个带上限的 `VecDeque`，因此长会话中内存不会无限增长。`src/services/streaming.rs` 使用了带界通道的 token 流，它目前每个 token 通知一次；面对高速流时请做批处理。

## 模式 9：避免实体重入

不要在实体的更新闭包内再次对同一个实体调用 `update()`。GPUI 会 panic 并报错 `cannot update <type> while it is already being updated`。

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

如果发现自己需要在同一个实体的 `entity.update()` 中再次调用 `entity.update()`，请调整结构，直接修改状态并交由渲染读取。[状态管理指南](/blog/state-management-gpui-entities/)更详细地介绍了实体访问模式。

## 检查清单

发布新视图或新订阅者前逐项核对：

- `render()` 中不包含 `entity.update()`、`cx.notify()`、`cx.subscribe()`、`cx.observe()`、`cx.spawn()` 或外部 I/O
- 每次 `cx.notify()` 仅在状态真正变化后调用
- 双向同步使用事件处理器，而非 `render()`
- 重建行的辅助函数在创建新行前调用 `row_subs.clear()`
- 观察者仅监听携带变化数据的最窄实体
- 外部副作用（WebView、文件、数据库）在重新应用前已缓存并比较
- 高吞吐流批处理写入有界缓冲区，每批仅调用一次 `cx.notify()`
- 每个 `Task<T>` 要么保存在实体字段上，要么显式调用 `.detach()`
- 异步任务在实体释放报错时 `break`，并检查 `operation_id` 过滤过期结果
- 同一更新路径内不对同一个实体发生重入的可变更新
