---
title: "使用 TestAppContext 测试 GPUI 应用"
label: 测试
description: "使用 Rust 测试 GPUI 应用：普通单元测试、使用 TestAppContext 测试实体和窗口、异步任务、insta 快照测试以及 gpui-starter 测试命令。"
---

不依赖 GPUI 的逻辑使用普通的 `#[test]`。创建实体、读取全局状态、打开窗口或运行后台任务的代码使用 `#[gpui_kit::test]`。运行启动模板的测试请使用 `cargo test -p gpui-starter --all-features`。分层结构详见[架构文档](/zh/docs/architecture/)。

## 选择测试属性

| 属性 | 适用场景 | 测试函数接收的参数 |
|------|----------|--------------------|
| `#[test]` | 不含 GPUI 类型的解析、校验、数据模型和状态机 | 无额外参数 |
| `#[gpui_kit::test]` | 实体（`cx.new()`）、全局状态、窗口 | `&mut TestAppContext` |
| `#[gpui_kit::test] async fn` | 任务、定时器、通道 | `&mut TestAppContext`，通过 `cx.run_until_parked()` 执行挂起任务 |

在测试模块中使用通配符导入 `gpui_kit` 会把 GPUI 自带的 `test` 宏引入作用域，从而遮蔽 `#[gpui_kit::test]`。请按名称导入所需项。

## 单元测试

撤销栈中的 `UndoModel` 仅保存普通数据，不依赖 GPUI，因此其测试是普通的 `#[test]` 函数。`src/services/undo_stack.test.rs` 的内容如下：

```rust
use super::*;

fn sample_entry() -> UndoEntry {
    UndoEntry {
        label: "Switch Theme".to_string(),
        undo_label: "Undo Theme Switch".to_string(),
        redo_label: "Redo Theme Switch".to_string(),
        created_at: AppTimestamp::now(),
        kind: UndoKind::ThemeMode {
            before: ThemeMode::Light,
            after: ThemeMode::Dark,
        },
    }
}

#[test]
fn record_clears_redo_history() {
    let mut model = UndoModel {
        future: vec![sample_entry()],
        ..UndoModel::default()
    };
    model.record(sample_entry());
    assert_eq!(model.past.len(), 1);
    assert!(model.future.is_empty());
}

#[test]
fn pop_undo_sets_rejected_reason_when_empty() {
    let mut model = UndoModel::default();
    assert!(model.pop_undo().is_none());
    assert_eq!(model.last_rejected.as_deref(), Some("nothing to undo"));
}
```

## 文件系统测试

涉及磁盘读写的测试请使用 `tempfile::tempdir()`。当 `TempDir` 被释放时，该目录会自动删除。`tests/e2e_lifecycle.rs` 在测试 SQLite 迁移时采用了这种方式：

```rust
#[test]
fn test_storage_initializes() {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("app.db");

    let conn = rusqlite::Connection::open(&db_path).expect("open connection");
    let version = gpui_starter::db_migrations::run_migrations(&conn).expect("run migrations");
    assert_eq!(version, 3, "migrations should bring schema to version 3");
    // ... more assertions in the source file
}
```

## 使用 TestAppContext 测试

`TestAppContext` 在单线程、确定性的执行器上运行任务。它需要 GPUI 的 `test-support` feature，该 feature 已在 `Cargo.toml` 的 `[dev-dependencies]` 中启用。本节中的 `Counter`、`MyView` 等视图类型均为示例。

### 实体状态

```rust
use gpui_kit::{AppContext as _, TestAppContext};

#[gpui_kit::test]
fn test_entity_state(cx: &mut TestAppContext) {
    let entity = cx.new(|cx| Counter::new(cx));

    let initial = entity.read_with(cx, |counter, _| counter.count);
    assert_eq!(initial, 0);

    entity.update(cx, |counter, cx| {
        counter.count = 42;
        cx.notify();
    });

    let updated = entity.read_with(cx, |counter, _| counter.count);
    assert_eq!(updated, 42);
}
```

### 窗口

渲染视图或派发输入的测试需要打开一个窗口，然后将上下文包装为 `VisualTestContext`。`open_window` 的闭包返回视图本身，而不是 `Entity`：

```rust
use gpui_kit::{px, size, TestAppContext, VisualTestContext};

#[gpui_kit::test]
fn test_with_window(cx: &mut TestAppContext) {
    let handle = cx.open_window(size(px(600.), px(400.)), |_, cx| MyView::new(cx));
    let mut cx = VisualTestContext::from_window(handle.into(), cx);
    // send input or read state through `cx`
}
```

### 异步测试

异步测试在 `async fn` 上使用 `#[gpui_kit::test]`。派生的任务不会自动执行，除非测试 `await` 它们或调用 `cx.run_until_parked()`：

```rust
#[gpui_kit::test]
async fn test_async_task(cx: &mut TestAppContext) {
    let entity = cx.new(|cx| MyComponent::new(cx));

    entity.update(cx, |comp, cx| comp.start_background_update(cx));

    let before = entity.read_with(cx, |comp, _| comp.value);
    assert_eq!(before, 0);

    cx.run_until_parked();

    let after = entity.read_with(cx, |comp, _| comp.value);
    assert_eq!(after, 10);
}
```

如果断言读取的是某个派生任务应当写入的值，请在该断言前加上 `cx.run_until_parked()`。

对于需要等待真实线程或操作系统 socket 的测试，先调用 `cx.executor().allow_parking()`，以便执行器可以等待外部事件。

## 模拟外部服务

共享辅助函数位于 `tests/common/mod.rs`。`qa_*` 文件和 `snapshot_tests.rs` 通过 `mod common;` 声明它。`manifest_path()` 相对于 crate 根目录解析路径，`read_file()` 读取指定路径，`repo_file()` 将仓库中的文件读取为字符串。

对于 SQLite，按上方文件系统测试的做法在临时目录中打开数据库即可。`src/services/storage/memory.rs` 中的 `MemoryStorage` 仅在关闭 `storage-sqlite` 时编译，因此默认构建的测试无法使用它。对于认证令牌，`gpui_auth::InMemoryStore` 实现了 `TokenStore`。

对于 GPUI 全局状态，使用 `cx.set_global(value)` 安装值。`TestAppContext` 没有 `remove_global`，需要通过 `cx.update(|cx| cx.remove_global::<T>())` 移除。使用 GPUI 组件的测试需先调用 `cx.update(gpui_kit::init)`。

## 测试表单校验

表单结构体派生自 `GpuiForm` 和 `Koruma`。每个带有 `#[koruma(...)]` 属性的字段都会由 `validate()` 检查并返回 `Result`。示例表单是 `src/features/pages/form_page.rs` 中的 `RegistrationForm`。校验直接作用于普通值，不需要 GPUI 上下文：

```rust
#[test]
fn empty_name_fails_validation() {
    let form = RegistrationForm {
        name: String::new(),
        email: "ada@example.com".to_string(),
        password: "secret".to_string(),
        phone: "+1 415 555 2671".to_string(),
        website: None,
    };
    assert!(form.validate().is_err());
}

#[test]
fn valid_form_passes() {
    let form = RegistrationForm {
        name: "Ada Lovelace".to_string(),
        email: "ada@example.com".to_string(),
        password: "secret".to_string(),
        phone: "+1 415 555 2671".to_string(),
        website: Some("https://example.com".to_string()),
    };
    assert!(form.validate().is_ok());
}
```

以上示例仅用于展示写法，并非从测试套件复制而来。字段配置请见[表单文档](/zh/docs/forms/)。

## 快照测试

gpui-starter 使用 `insta` 输出 YAML 快照。`tests/snapshot_tests.rs` 覆盖配置默认值、主题文件结构和更新清单。快照是内联的，预期输出直接写在测试里：

```rust
#[test]
fn test_config_default_serialization() {
    let config = AppConfig::default();
    insta::assert_yaml_snapshot!(
        &config,
        @r#"
        version: 1
        theme: Default Light
        scrollbar_show: ~
        locale: ~
        active_route:
          Page: Home
        # remaining fields
        "#
    );
}
```

上述示例已精简。`tests/snapshot_tests.rs` 导入了 `updater` 模块，因此默认 features 下无法编译，需使用 `--all-features` 运行。

运行 `cargo insta review` 接受或拒绝变更。可通过 `cargo install cargo-insta` 安装该命令。待审变更会写入 `*.pending-snap` 文件，git 会忽略它们。

## 集成测试

`tests/` 目录下的文件是集成测试目标，覆盖单元测试难以触及的跨模块行为。

### 导航

`tests/e2e_navigation.rs` 在没有 GPUI 上下文的情况下检查深度链接解析和侧边栏页面注册。深度链接协议详见[路由文档](/zh/docs/routing/)。

```rust
#[test]
fn test_route_parsing() {
    let cases = &[
        ("gpui-starter://home", AppRoute::Page(Page::Home)),
        ("gpui-starter://form", AppRoute::Page(Page::Form)),
        ("gpui-starter://settings", AppRoute::Page(Page::Settings)),
    ];

    for (url, expected) in cases {
        let parsed = AppRoute::parse_deep_link(url)
            .unwrap_or_else(|e| panic!("failed to parse {url}: {e}"));
        assert_eq!(parsed, *expected);
    }
}
```

### 生命周期

`tests/e2e_lifecycle.rs` 覆盖 panic hook、崩溃标记、单实例限制、命令行预检、配置加载和存储迁移。

## 运行测试

只要 Cargo 构建集成测试，就必须传入 `--all-features`。直接运行 `cargo test` 会因 `tests/snapshot_tests.rs` 编译失败。

```bash
# Root package, all features
cargo test -p gpui-starter --all-features

# Root package plus gpui-auth and the collab crates
just test

# Generator workspace, default and --no-default-features
just gen-test

# Tests in one module
cargo test -p gpui-starter --lib route

# One test by name
cargo test -p gpui-starter --lib pop_undo_sets_rejected_reason

# Print output from passing tests
cargo test -p gpui-starter --all-features -- --nocapture

# Backtrace on failure
RUST_BACKTRACE=1 cargo test -p gpui-starter --all-features

# Snapshot tests, then review changes
cargo test -p gpui-starter --all-features --test snapshot_tests
cargo insta review

# Integration targets
cargo test -p gpui-starter --all-features --test e2e_lifecycle --test e2e_navigation
```

## 测试组织

将单元测试放在同级的 `*.test.rs` 文件中，并在模块内声明：

```rust
// src/services/undo_stack.rs
#[cfg(test)]
#[path = "undo_stack.test.rs"]
mod undo_stack_test;
```

测试文件以 `use super::*;` 开头，以便访问该模块的成员。
