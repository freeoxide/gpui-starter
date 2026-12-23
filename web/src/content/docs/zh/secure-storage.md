---
title: "在 Rust 和 GPUI 中使用操作系统钥匙串存储密钥"
label: "安全存储"
description: "在 GPUI 应用中将令牌存入 macOS Keychain、Windows Credential Manager 或 Linux keyutils，并了解哪些后端在重启后保留数据。"
---

`secure_storage` 模块（`src/services/secure_storage.rs`）将密钥值存储在操作系统凭据存储中。它封装了 [keyring](https://crates.io/crates/keyring) crate（v3.6.3），暴露了五个函数：`initialize`、`snapshot`、`set_secret`、`get_secret` 和 `delete_secret`。密钥值不会出现在 SQLite 或日志输出中。

该模块仅在启用 `auth-core` feature 时编译。默认的 `standard` 组合会启用它。使用 `--no-default-features` 的构建会排除该模块。在 Linux 上，存储的密钥会在重启后丢失（请参阅 [平台凭据存储](#platform-credential-stores)）。

## 平台凭据存储

| 平台 | 后端 |
|------|------|
| macOS | Keychain Services (`apple-native`) |
| Linux | Kernel keyutils (`linux-native`) |
| Windows | Credential Manager (`windows-native`) |

后端在编译时根据 `Cargo.toml` 中 `keyring` 依赖的 feature 选择。请保留全部三个 feature。缺少对应存储 feature 的平台会回退到 keyring 的内存模拟实现，写入会被丢弃，读取什么也找不到。

Linux 后端将密钥存储在内核内存中，不需要 Secret Service 守护进程。重启会清空它们，因此用户需要重新登录。密钥在注销后可以保留：keyring 还会将其链接到用户的 [持久化钥匙串](https://man7.org/linux/man-pages/man7/persistent-keyring.7.html)，除非再次访问，否则会在 `/proc/sys/kernel/keys/persistent_keyring_expiry` 指定的时间后过期。[keyring keyutils 文档](https://docs.rs/keyring/3.6.3/keyring/keyutils/index.html) 对此行为有详细说明。

要在 Linux 重启后保留密钥，请将 `keyring` 依赖切换到 Secret Service 相关 feature，例如 `sync-secret-service` 或 `linux-native-sync-persistent`。starter 默认未启用其中任何一个。

## 可用性检查与降级模式

启动时，`src/app/init.rs` 会调用 `secure_storage::initialize(cx)`。它为 `gpui-starter` / `availability-check` 构建一个 keyring 条目。该探测从不读取或写入凭据，因此不能证明钥匙串允许访问。

如果探测失败，快照会记录错误，`secure_storage` 能力会被标记为 `degraded`，且 `enabled` 设为 false。

随时读取当前状态：

```rust
let snap = secure_storage::snapshot(cx);
if !snap.available {
    // keyring is unreachable, show degraded UI
}
```

能力行会显示在 [诊断](/zh/docs/diagnostics/) 页面上。

## API 参考

`initialize`、`set_secret`、`get_secret` 和 `delete_secret` 接收 `&mut App`。`snapshot` 接收 `&App`。在 wasm 上，`initialize` 会报告存储不可用，所有读、写和删除操作都会返回错误。

### `initialize`

```rust
pub fn initialize(cx: &mut App)
```

在启动时调用一次。探测钥匙串、设置全局 `SecureStorageSnapshot` 并注册能力。无返回值。

### `snapshot`

```rust
pub fn snapshot(cx: &App) -> SecureStorageSnapshot
```

返回当前状态的克隆。如果 `initialize` 尚未运行，返回 `available` 为 false 的默认快照。

### `set_secret`

```rust
pub fn set_secret(
    service: &str,
    key: &str,
    value: &str,
    cx: &mut App,
) -> Result<(), SecureStorageError>
```

写入密钥值。成功时清除 `last_error`；失败时将错误文本存入 `last_error` 并返回错误。

### `get_secret`

```rust
pub fn get_secret(
    service: &str,
    key: &str,
    cx: &mut App,
) -> Result<Option<SharedString>, SecureStorageError>
```

条目存在时返回 `Ok(Some(value))`，不存在时返回 `Ok(None)`，读取失败时返回 `Err`。成功时清除 `last_error`；读取失败时保持 `last_error` 不变。

### `delete_secret`

```rust
pub fn delete_secret(
    service: &str,
    key: &str,
    cx: &mut App,
) -> Result<(), SecureStorageError>
```

条目不存在时返回 `Ok(())`。其他失败返回 `Err`。两种结果都会更新 `last_error`。

`set_secret`、`get_secret` 和 `delete_secret` 会阻塞调用线程，直到钥匙串响应。starter 自带的设置演示会在后台任务中运行 crate 私有的 `*_blocking` 变体；请参阅 `src/features/pages/settings/dev_sections/runtime_sections.rs` 中的 `spawn_keyring_demo`。

## 错误类型

```rust
#[derive(Debug, thiserror::Error)]
pub enum SecureStorageError {
    EntryCreation { service: String, key: String, reason: String },
    SetFailed { service: String, key: String, reason: String },
    GetFailed { service: String, key: String, reason: String },
    DeleteFailed { service: String, key: String, reason: String },
}
```

每个变体都携带 service、key 和原因字符串。原因使用字符串而不是 `keyring::Error`，以便该枚举可以在没有 keyring crate 的 wasm 上编译。

## 参考模式：SQLite 中的不透明 ID

将引用保存在数据库中，将密钥值保存在钥匙串中。starter 的认证模块不使用引用表，而是以提供商 ID 为键，将每个提供商的令牌 JSON 保存在钥匙串的 `gpui-starter.auth` 服务下。

示例中的表名和列名仅作说明。starter 并没有 `secret_refs` 表。

```sql
-- WRONG: secret value in the database
INSERT INTO environments (name, api_token) VALUES ('prod', 'sk-abc123');

-- CORRECT: opaque reference in the database
INSERT INTO secret_refs (id, service, key) VALUES (?, 'gpui-starter', 'prod-api-token');
-- actual value lives in the OS keyring under service='gpui-starter', key='prod-api-token'
```

读取密钥时，先加载引用行，再使用存储的 service 和 key 调用 `get_secret`。请参阅 [架构指南](/zh/docs/architecture/) 中的 Secrets 小节了解该规则。

## 在视图中使用密钥

```rust
use crate::secure_storage;

fn save_api_token(token: &str, window: &mut Window, cx: &mut Context<SettingsView>) {
    let message = match secure_storage::set_secret(
        "gpui-starter",
        "api-token",
        token,
        cx,
    ) {
        Ok(()) => "API token saved to keyring".to_string(),
        Err(err) => format!("Failed to save token: {err}"),
    };
    window.push_notification(message, cx);
}

fn load_api_token(cx: &mut Context<SettingsView>) -> Option<String> {
    secure_storage::get_secret("gpui-starter", "api-token", cx)
        .ok()
        .flatten()
        .map(|s| s.to_string())
}
```

此示例在 UI 线程上调用钥匙串。在实际应用中，请在后台任务中执行它们。

`set_secret` 会更新 `last_error`，因此诊断页面无需额外接线即可显示写入失败。

## 日志策略

每个操作都通过 `tracing` 以 `gpui_starter::secure_storage` 为 target 记录日志。日志行只包含 `service` 和 `key` 字段，从不记录密钥值：

```rust
tracing::info!(
    target: "gpui_starter::secure_storage",
    service,
    key,
    "secret written"
);
```

任何接触密钥的新代码都应遵循同一规则：记录标识符，不记录载荷。

## 不依赖操作系统钥匙串进行测试

模块暴露的是自由函数，因此测试无法直接替换它们。请在调用前放一个 trait，就像 `gpui-auth` 对 `TokenStore` 和应用中 `src/services/auth.rs` 的 `KeyringStore` 所做的那样，并在测试中提供内存实现。

对于 UI 测试，将全局 `SecureStorageSnapshot` 的 `available` 设为 `false` 即可测试降级路径。

`src/services/auth.test.rs` 中的认证测试使用真实的操作系统钥匙串，在探测报告不可用时跳过。

## 防止密钥进入导出的配置

starter 没有配置导出功能。如果你添加该功能：

1. 将密钥值替换为占位符，或直接省略。
2. 仅存储 service 和 key 配对，以便导入的配置在目标机器上重新绑定密钥。
3. 绝不记录原始密钥值。
