---
title: "GPUI 中的撤销与重做：命令模式栈"
label: 撤销与重做
description: "gpui-starter 的撤销栈如何用 Rust 记录、反转和重放应用操作，编辑菜单如何使用它，以及如何添加自定义的撤销操作。"
---

撤销栈（`src/services/undo_stack.rs`）是一个采用命令模式的可逆应用操作历史栈。目前仅记录一种操作：在浅色和深色主题模式之间切换。文本输入框保留各自的撤销历史。

当用户执行被记录的操作时，栈会保存操作前后的值。撤销会弹出最新条目、应用其逆操作，并将该条目移至重做栈；重做则执行相反的过程。

撤销和重做位于编辑（Edit）菜单和命令面板中，应用未为两者绑定键盘快捷键。GPUI 全局状态的工作方式请参阅[架构](/zh/docs/architecture/)。

## 数据模型

该栈是名为 `UndoState` 的 GPUI 全局状态。

```rust
#[derive(Clone, Debug, Default)]
pub struct UndoState {
    pub past: Vec<UndoEntry>,
    pub future: Vec<UndoEntry>,
    pub applying: bool,
    pub last_rejected: Option<String>,
}
```

| 字段 | 用途 |
|-------|---------|
| `past` | 可用于撤销的条目。最后一个元素为最新条目。 |
| `future` | 可用于重做的条目。最后一个元素为最近一次被撤销的条目。 |
| `applying` | 正在应用撤销或重做时设为 `true`，此时 `record` 会忽略调用。 |
| `last_rejected` | 上次撤销或重做发现栈为空的原因：`"nothing to undo"` 或 `"nothing to redo"`。 |

每个条目：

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

- `past` 中最新条目的 `label` 和 `created_at` 会显示在诊断页面上。
- `can_undo` 和 `can_redo` 返回 `undo_label` 和 `redo_label`。菜单则显示本地化后的 "Undo" 和 "Redo" 标签。
- `kind` 是带类型的负载数据，用于指示系统如何执行逆操作和正向操作。

### UndoKind

```rust
#[derive(Clone, Debug)]
pub enum UndoKind {
    ThemeMode { before: ThemeMode, after: ThemeMode },
}
```

每个变体同时保存前后两种状态，以便逆操作和正向操作都能直接取得所需值。

## 初始化

在应用启动时调用 `undo_stack::initialize(cx)`（如 `src/app/init.rs` 所示）。它会安装 `UndoState` 全局状态，并将 `undo_stack` 能力标记为已支持且已启用。

## 记录操作

`set_theme_mode` 会记录变更；而 `record` 为 `false` 时的 `set_theme_mode_with_record` 不会记录。

两者均位于 `src/services/theme.rs`：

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

外观（Appearance）菜单、设置（Settings）页面以及 `ThemeLight` 和 `ThemeDark` 命令都会调用 `set_theme_mode`，因此它们都会被记录。从主题（Theme）菜单中选择具名主题不会被记录。撤销和重做在应用变更时将 `record` 设为 `false`，以避免将此次变更再次记录下来。

当 `before == after` 时，`record_theme_mode_change` 不做任何操作；选择当前模式不会添加条目。

当 `applying` 为真时，`UndoModel::record` 会忽略调用。否则它会将条目推入 `past`、清空 `future` 并重置 `last_rejected`。清空 `future` 意味着撤销后执行新操作会丢弃重做历史。

## 撤销与重做

```rust
undo_stack::undo(cx); // returns bool
undo_stack::redo(cx); // returns bool
```

对应的栈为空时，两者都返回 `false` 并设置 `last_rejected`。否则 `undo` 会弹出 `past`、设置 `applying`、调用 `apply_inverse`、清除 `applying`，再将条目推入 `future`。`redo` 以相同方式使用 `apply_forward` 和 `past`。

```rust
fn apply_inverse(kind: &UndoKind, cx: &mut App) {
    match kind {
        UndoKind::ThemeMode { before, .. } => {
            crate::services::theme::set_theme_mode_with_record(*before, false, cx)
        }
    }
}
```

`apply_forward` 逻辑相同，只是使用 `after`。

## 菜单集成

编辑菜单项在 `src/shell/menus.rs` 中构建，其启用状态来自 `commands::availability`：

```rust
MenuItem::action(
    crate::i18n::localize("menu_edit_undo"),
    ExecuteCommand(CommandId::Undo),
)
.disabled(!commands::availability(CommandId::Undo, cx).enabled),
```

在 `src/services/commands.rs` 中，可用性检查会读取撤销栈：

```rust
CommandId::Undo => {
    let undo = crate::undo_stack::can_undo(cx);
    CommandAvailability {
        enabled: undo.is_some(),
        disabled_reason: disabled_reason("command_reason_no_undo", undo.is_none()),
    }
}
```

栈为空时，原因为 "No undo available"（`locales/en.yml`）。重做使用 `command_reason_no_redo`。

选中菜单项后会运行 `commands::execute`，它调用 `undo_stack::undo(cx)` 并忽略返回值。

`menus::init` 会监听 `UndoState`，每次变化时重建菜单栏，使启用状态保持最新。

## 命令面板集成

Undo 和 Redo 是 `src/services/commands.rs` 中 `REGISTRY` 表的条目，可用性与菜单一致。命令面板在 macOS 上通过 `Cmd+K` 打开，在其他平台上通过 `Ctrl+K` 打开（`src/services/keys.rs` 中的 `TOGGLE_SEARCH`）。请参阅[命令启动器](/zh/docs/command-launcher/)。

在代码中运行它们：

```rust
commands::execute(CommandId::Undo, cx);
commands::execute(CommandId::Redo, cx);
```

## 读取状态

```rust
let state = undo_stack::snapshot(cx);

if let Some(label) = undo_stack::can_undo(cx) {
    println!("Can undo: {}", label);
}
if let Some(label) = undo_stack::can_redo(cx) {
    println!("Can redo: {}", label);
}
```

三个函数都接收 `&App`。`snapshot` 会完整克隆两个栈；`can_undo` 和 `can_redo` 只克隆一个标签。诊断页面展示两个栈的大小、最新条目的标签和时间戳，以及 `last_rejected`。

## 扩展新操作

新增一个可逆操作需要四处改动。

### 第 1 步：添加 UndoKind 变体

在 `src/services/undo_stack.rs` 中：

```rust
#[derive(Clone, Debug)]
pub enum UndoKind {
    ThemeMode { before: ThemeMode, after: ThemeMode },
    LocaleChange { before: String, after: String },
}
```

### 第 2 步：添加记录函数

参照 `record_theme_mode_change` 编写。该文件中的标签是纯英文字符串，因为菜单会改用本地化标签：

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

### 第 3 步：处理应用与反转

在 `apply_inverse` 中添加使用 `before` 的分支，在 `apply_forward` 中添加使用 `after` 的分支。`src/services/locale.rs` 中的 `set_locale` 不会记录历史，因此两个分支都可以直接调用它：

```rust
UndoKind::LocaleChange { before, .. } => crate::services::locale::set_locale(before, cx),
```

如果 setter 本身会记录历史，`applying` 守卫会在撤销或重做期间丢弃嵌套的 `record` 调用。

### 第 4 步：调用记录函数

在触发操作的位置（菜单处理函数、按钮或命令），修改前先读取旧值：

```rust
let before = current_locale(cx).to_string();
set_locale("zh-CN", cx);
undo_stack::record_locale_change(before, "zh-CN".to_string(), cx);
```

## 测试

`src/services/undo_stack.test.rs` 包含以下场景的普通 `#[test]`：

- 记录新条目会清空重做历史。
- 在 `applying` 为真时发出的记录会被忽略。
- 在空栈上调用 `pop_undo` 和 `pop_redo` 会返回 `None` 并设置 `last_rejected`。
- 撤销后再重做会恢复该条目。

同一文件中的 `undo_and_redo_replay_a_recorded_theme_change` 在 `#[gpui_kit::test]` 下运行，并在每一步之后检查主题。新变体可采用相同方式测试。测试框架请参阅[测试](/zh/docs/testing/)。

## 设计约束

- **无大小上限。** `past` 和 `future` 会无限增长。对于文本编辑或画布绘图等高频操作，应在 `UndoModel::record` 中添加上限。
- **整个应用共享一个栈。** 不区分窗口或文档作用域。如需多文档支持，可按文档 ID 为栈建立索引。
- **同步应用。** `apply_inverse` 和 `apply_forward` 在主线程上运行。对于异步工作，请在工作完成后再记录条目。
