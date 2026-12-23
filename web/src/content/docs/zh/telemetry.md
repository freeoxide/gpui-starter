---
title: "Rust 桌面应用的可选遥测（OTLP）"
label: 遥测
description: "gpui-starter 如何处理遥测：默认关闭、本地日志、位于特性标志后的 OTLP 导出器、用户同意机制，以及为何目前尚未导出事件。"
---

遥测功能位于 `src/services/telemetry/mod.rs`，接收端（sink）位于 `sink.rs`。通过 `use crate::telemetry;` 引入。默认处于禁用状态，只有以 `consented` 为 `true` 调用 `set_mode` 时才会启用某个模式。

## 工作原理

遥测使用 `TelemetrySink` trait，共有三种实现：

| Sink | 模式 | 行为 |
|------|------|-------------|
| `DisabledSink` | `Disabled`，或任何 `consented` 为 `false` 的模式 | 所有调用均返回 `Ok(())`。不记录也不导出任何内容。 |
| `LocalSink` | `LocalOnly` | 通过 `tracing` 以 `debug` 级别记录事件、以 `warn` 级别记录错误。不发起网络请求。 |
| `RemoteSink` | `Remote` | 通过 `tracing` 记录调用。仅在启用 `otlp` 特性时通过 OTLP 导出跟踪数据。详见下方 Remote 说明。 |

每次调用 `set_mode` 都会直接切换 sink，无需重启。

## 遥测模式

```rust
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TelemetryMode {
    #[default]
    Disabled,
    LocalOnly,
    Remote,
}
```

**Disabled** 是默认模式。调用会成功且不记录任何内容，但 `events_recorded` 仍会递增。

**LocalOnly** 将事件和错误写入 `tracing` 订阅器。订阅器会输出到 stdout 和应用日志目录下的每日文件 `gpui-starter.log`。过滤器读取 `RUST_LOG` 并叠加 `src/services/logging.rs` 中的默认配置（默认启用 `gpui_starter=trace`）。

**Remote** 通过 HTTP/Protobuf 导出跟踪数据，且仅在包含 `otlp` 特性的构建中生效：

- 导出器向 `{endpoint}/v1/traces` 发送 POST 请求。端点为基础 URL。
- 导出器依赖应用的 Tokio 运行时；若无运行时，则不会安装导出器。
- 未启用 `otlp` 时不会安装任何导出器。若用户已同意，`set_mode` 会设置 `last_error`，每次记录调用都会失败且不计入总数。
- 记录调用不会创建 span，只写入 `tracing` 日志行，因此 `record_event` 和 `record_error` 不会向收集器（collector）发送事件数据。

## 初始化

在任何记录事件的代码之前，在启动阶段调用 `telemetry::initialize(cx)`。`src/app/init.rs` 已完成该调用。

`initialize` 会安装 `TelemetrySnapshot` 和 `TelemetryRuntime` 全局状态，然后从应用配置读取 `telemetry_mode`。如果保存的模式不是 `Disabled`，它会以 `consented` 为 `true` 调用 `set_mode`。同意状态不会持久化保存，因此已保存的非禁用模式会在每次启动时自动重新启用，而不会再次询问用户。

## 设置模式

```rust
use crate::telemetry::{self, TelemetryMode};

// User consented and picked local-only logging
telemetry::set_mode(TelemetryMode::LocalOnly, true, None, cx);

// User wants remote export to a custom collector
telemetry::set_mode(
    TelemetryMode::Remote,
    true,
    Some("https://telemetry.example.com:4318"),
    cx,
);

// User opted out
telemetry::set_mode(TelemetryMode::Disabled, false, None, cx);
```

`endpoint` 参数仅在 `Remote` 模式下使用。传入 `None` 会按[端点解析](#端点解析)中的顺序解析。该参数不会被保存；重启后，已保存的 `Remote` 模式会使用环境变量或默认端点。

`set_mode` 仅在 `consented` 为 `true` 时保存该模式。未同意时保存为 `Disabled`，以确保下次启动时遥测处于关闭状态。

## 记录事件与错误

```rust
telemetry::record_event("settings_test_event", cx);
telemetry::record_error("settings_test_error", cx);
telemetry::set_user_property("segment", "beta", cx);
```

成功的调用会递增 `events_recorded` 并清除 `last_error`。失败的调用会设置 `last_error` 且不递增计数。

## 刷新与关闭

```rust
telemetry::flush(cx);     // safe to call repeatedly
telemetry::shutdown(cx);  // call once, at app exit
```

- `flush` 在后台执行器上运行，会在导出完成前返回。其结果会写入 `last_error`。
- 启用 `otlp` 时，`flush` 调用 tracer provider 的 `force_flush`，provider 继续运行。没有 provider 时，`Disabled` 和 `LocalOnly` 模式下 `flush` 成功；`Remote` 模式下失败并设置 `last_error`。
- `shutdown` 会先刷新，然后关闭全局 OpenTelemetry tracer provider。应用在关闭时通过 `src/app/init.rs` 调用它。

## 读取遥测状态

`telemetry::snapshot(cx)` 返回 `TelemetrySnapshot` 全局状态的克隆，若未设置则返回默认值。

### TelemetrySnapshot 字段

| 字段 | 类型 | 说明 |
|-------|------|-------------|
| `compiled` | `bool` | 启用 `otlp` 特性构建时为 `true`。`standard` 和 `full` 均未启用它。 |
| `consented` | `bool` | 由 `set_mode` 设置。启动恢复已保存的非禁用模式时会将其设为 `true`。 |
| `enabled` | `bool` | `consented && mode != Disabled`。实际开关状态。 |
| `mode` | `TelemetryMode` | 当前模式。 |
| `endpoint_redacted` | `Option<String>` | 主机和端口，路径替换为 `/…`（例如 `telemetry.example.com:4318/…`）。在 `set_mode` 运行前为 `None`。包括 `Disabled` 在内的所有模式都会填充。 |
| `events_recorded` | `u64` | 返回 `Ok` 的记录调用计数。切换模式不会重置，且包含禁用期间的调用。 |
| `last_error` | `Option<String>` | 上次在 `set_mode` 安装导出器、记录调用或刷新时发生的失败。下次成功的记录调用、刷新或 `set_mode` 会将其清除。 |

## 端点解析

`set_mode` 按以下顺序解析端点，空值会被跳过：

1. `endpoint` 参数。
2. 环境变量 `OTEL_EXPORTER_OTLP_ENDPOINT`。每次调用 `set_mode` 时都会读取。
3. `http://localhost:4318`。

```rust
// Explicit endpoint
telemetry::set_mode(TelemetryMode::Remote, true, Some("https://my-collector:4318"), cx);

// Let the env var or default decide
telemetry::set_mode(TelemetryMode::Remote, true, None, cx);
```

端点是基础 URL，导出器会自动追加 `/v1/traces`。

## Cargo 特性：`otlp`

根目录 `Cargo.toml` 定义了该特性：

```toml
[features]
otlp = ["dep:opentelemetry-otlp", "dep:opentelemetry_sdk"]
```

`otlp` 默认关闭，不属于 `standard` 或 `full`。它启用 `opentelemetry-otlp`（带 `http-proto` 和 `reqwest-client`）和 `opentelemetry_sdk`（带 `rt-tokio` 和 `trace`）。版本在 `Cargo.toml` 中指定。

```bash
cargo build --features otlp
```

## 能力系统集成

每次 `set_mode`、记录和刷新调用都会更新应用全局注册表中的 `telemetry` 能力（`Capability::TELEMETRY`）：

- `supported` 为 `compiled`。
- `enabled` 为 `enabled`。
- 当设置了 `last_error` 时，`degraded` 为 `true`。
- 当 `consented` 为 `false` 时，`reason` 为 `telemetry disabled until consent`。
- `last_error` 从快照复制而来。

诊断页面会展示该状态。请参阅[诊断](/zh/docs/diagnostics/)。

## 自定义 sink

`TelemetrySink` trait 有四个方法：

```rust
pub trait TelemetrySink: Send + Sync {
    fn record_event(&self, name: &str) -> Result<(), TelemetryError>;
    fn record_error(&self, error: &str) -> Result<(), TelemetryError>;
    fn set_user_properties(&self, key: &str, value: &str) -> Result<(), TelemetryError>;
    fn flush(&self) -> Result<(), TelemetryError>;
}
```

目前没有注册 API。`set_mode` 通过匹配 `(mode, consented)` 来选择 sink。要添加新的 sink，请在 `src/services/telemetry/mod.rs` 中新增 `TelemetryMode` 变体并在 `set_mode` 中添加匹配分支。

## 测试

`src/services/telemetry.test.rs` 覆盖了端点解析、端点脱敏以及启用和未启用 `otlp` 时的 `RemoteSink`。其中的 `FakeSink` 带有 `fail_record` 和 `fail_flush` 标志用于模拟错误。测试通过设置 `TelemetryRuntime` 全局状态安装 sink，然后检查 `snapshot(cx)` 和对应能力。GPUI 测试框架请参阅[测试](/zh/docs/testing/)。

## 相关文档

- [架构](/zh/docs/architecture/)：GPUI 实体与异步模式。
- [测试](/zh/docs/testing/)：GPUI 测试框架与 `TestAppContext`。
- [诊断](/zh/docs/diagnostics/)：运行时遥测行与能力状态。
