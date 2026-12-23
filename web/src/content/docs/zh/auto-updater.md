---
title: "Rust 桌面自动更新器：GPUI 的更新检查"
label: "自动更新"
description: "gpui-starter 更新器的功能：检查 JSON 清单、通知用户，并应用已暂存且经 Ed25519 签名的二进制文件。它不负责下载更新。"
---

更新器（`src/services/updater/mod.rs`）做两件事：检查 JSON 清单中是否有新版本并通知用户，以及在启动时安装由其他组件预先暂存的已签名二进制文件。它不负责下载更新。

它只是一个起点，而非完整的更新系统。在正式发布前：

- **启用 feature。** 使用 `--features updater` 构建。默认的 `standard` 组合不包含它，`full` 包含。
- **为打包构建添加该 feature。** 脚本和 `.github/workflows/release.yml` 使用默认 feature 构建，因此即使设置了 `GPUI_UPDATE_MANIFEST_URL`，生成的安装包中也不包含更新器。
- **替换公钥。** 提交在仓库中的 `src/services/updater_public_key.bin` 是由 32 个零字节组成的占位符，不提供任何保护。请参阅 [生成密钥](#generating-keys)。
- **开启自动检查。** 它默认关闭。
- **编写下载步骤。** 获取安装包、将其暂存，并写入 [替换标记](#applying-an-update)。

## 更新生命周期

状态为以下五种之一：

```flow
`Idle`

`Checking`
  `UpToDate`
  `Available { version, notes }`
  `Error`  # on failure
```

```rust
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Available { version: String, notes: String },
    Error(String),
}
```

当前状态存储在 GPUI 全局状态 `UpdateSnapshot` 中，可通过 `updater::snapshot(cx)` 读取。`src/shell/status_bar.rs` 中的状态栏会显示该状态。

### 何时触发检查

自动检查在两个时机运行。两者都要求配置项 `update_check_on_startup` 为 `true`（默认 `false`），并且清单 URL 不是占位符（参见 `src/services/updater/mod.rs` 中的 `auto_checks_enabled`）。

1. **启动时**：`initialize(cx)` 调用后 5 秒。
2. **周期性**：每 4 小时一次，仅在状态为 `Idle`、`UpToDate` 或 `Error` 时触发。

每次检查前，更新器会检测网络连接。如果应用处于离线状态，检查会立即失败并进入重试流程。

## 初始化

在应用启动且 Tokio 运行时安装完成后调用 `initialize`：

```rust
gpui_starter::updater::initialize(cx);
```

它会安装 `UpdateSnapshot` 全局状态并启动检查循环。该函数仅在启用 `updater` Cargo feature 时存在（同时也会启用 `notifications`）。

## 检查更新

目前没有用于手动检查的公开入口。`check_for_updates` 位于私有模块 `check` 中，因此 `src/services/updater/` 之外的代码无法调用它。

如果状态已经是 `Checking`，调用不会执行任何操作。在 wasm 上，检查直接报告 `UpToDate` 而不会获取清单。成功时会将清单版本与当前运行版本比较。如果清单版本更新，状态变为 `Available` 并记录一条通知。只有当用户启用了通知时，该通知才会发送到操作系统。

## 应用更新

starter 不负责下载更新包，也不会写入替换标记。你的下载代码或安装程序必须在应用数据目录的 `updates` 文件夹下写入 `pending-swap.json`。该标记包含三个字段：

- `source_path`：已暂存的可执行文件（单个文件）。
- `version`：必须比当前运行版本更新。
- `signature`：对已暂存文件的 SHA-256 摘要进行的 base64 编码 Ed25519 签名。

`check_pending_swap` 在启动时运行，按如下方式处理该标记：

- 如果 `version` 不是更新的版本，标记会被删除且不做任何更改。
- 如果 `signature` 为空或验签失败，标记会被删除、不安装任何内容，且状态变为 `Error`。
- 否则会替换正在运行的可执行文件。如果替换失败，保留标记且状态变为 `Error`。

macOS 的 `.app` 包无法作为来源。代码中虽然有包替换逻辑，但签名验证会先执行，并将 `source_path` 作为文件读取。`.app` 包是目录，因此读取会失败并拒绝更新。

## 清单格式

更新器从编译时设置的 URL 获取 JSON 清单（参阅 [清单 URL](#manifest-url)）。以下示例使用虚构值：

```json
{
  "version": "1.2.0",
  "release_notes": "Fixed crash on startup.",
  "platforms": {
    "macos-aarch64": {
      "url": "https://github.com/<owner>/<repo>/releases/download/v1.2.0/GPUI-Starter-1.2.0.dmg",
      "signature": "base64-encoded-ed25519-signature",
      "size": 84926864
    },
    "windows-x86_64": {
      "url": "https://github.com/<owner>/<repo>/releases/download/v1.2.0/GPUI-Starter-1.2.0-x86_64-windows.exe",
      "signature": "base64-encoded-ed25519-signature",
      "size": 42318848
    }
  }
}
```

只有 `version` 和 `release_notes` 会影响检查。更新器会解析 `platforms`，但没有代码读取各平台的 `url`、`signature` 或 `size`。应用内不会验证清单中的签名，仅验证替换标记中的签名（参阅 [应用更新](#applying-an-update)）。省略 `release_notes` 和 `platforms` 时默认为空。

生成的清单使用以下键：`macos-aarch64` 和 `macos-x86_64`（均指向通用 DMG），以及 `windows-x86_64`（裸 exe）。其中不包含 Linux 条目。

## 配置

### 清单 URL

URL 在编译时从环境变量 `GPUI_UPDATE_MANIFEST_URL` 读取：

```bash
GPUI_UPDATE_MANIFEST_URL=https://releases.myapp.com/manifest.json cargo build --release --features updater
```

如果未设置，URL 为占位符 `https://releases.example.com/manifest.json`，自动检查将保持关闭。发布工作流会将其设置为 `https://<owner>.github.io/<repo>/manifest.json`。

部分构建脚本要求不设置该变量，另一些则要求必须设置。设置该变量时 `build-deb.sh`、`build-rpm.sh` 和 `build-flatpak.sh` 会失败；未设置时 `build-appimage.sh` 和 `build-windows-portable.sh` 会失败。

### 更新渠道

配置项 `update_channel`（默认 `"stable"`）在启动时读取并存储在 `UpdateSnapshot.update_channel` 中。已知值为 `stable`、`beta` 和 `nightly`。其他值会触发配置 lint 警告，空值回退为 `stable`。渠道不会改变清单 URL 或版本检查逻辑，也没有运行时 setter。

### 重试与退避

检查失败会将状态设为 `Error`，并依次在 30 秒、60 秒和 120 秒后重试。第三次重试仍失败后，更新器会发送“Update check failed”通知并停止重试。周期性定时器仍会在 `Error` 状态下继续执行检查。检查成功会重置重试计数器。

### 时间常量

| 常量 | 值 | 用途 |
|------|----|------|
| `STARTUP_CHECK_DELAY_SECS` | 5 | 启动后首次检查前的延迟 |
| `PERIODIC_CHECK_INTERVAL_SECS` | 14400 (4h) | 自动检查的时间间隔 |
| `MAX_UPDATE_RETRIES` | 3 | 单次检查的最大重试次数 |
| `RETRY_BASE_DELAY_SECS` | 30 | 指数退避的基础延迟 |

## Ed25519 签名

替换标记的签名通过 `include_bytes!` 编译进应用的 32 字节原始公钥（`src/services/updater_public_key.bin`）进行校验。仓库中提交的文件是全零占位符，攻击者可以针对该密钥伪造签名，因此发布前必须替换。

### 生成密钥

使用 Python 的 `cryptography` 包生成密钥对：

```bash
python3 -c "
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat
key = Ed25519PrivateKey.generate()
pub = key.public_key().public_bytes(Encoding.Raw, PublicFormat.Raw)
open('updater_public_key.bin', 'wb').write(pub)
import base64; print(base64.b64encode(key.private_bytes_raw()).decode())
"
```

将 `updater_public_key.bin` 放到 `src/services/updater_public_key.bin`。将打印出的 base64 私钥保存为 GitHub Secret `UPDATE_SIGNING_KEY`。

## 发布流水线

`.github/workflows/release.yml` 在推送 `v*` 标签或带版本号手动触发时运行。标签必须与 `Cargo.toml` 中的 `version` 一致，否则发布任务会失败。

1. **构建**：`build-macos` 构建通用二进制文件并打包 DMG。配置了 Apple secrets 时会对 `.app` 进行签名和公证，否则进行临时（ad hoc）签名。`build-linux` 为每种架构生成 tarball、deb、rpm 和 AppImage 包。`build-windows` 生成裸 exe、zip 和 Inno Setup 安装程序。`build-flatpak` 生成 Flatpak 包。每个任务都会上传产物。目前尚未基于这组完整任务发布过版本：最新发布版本 v0.2.0 仅包含一个 Apple Silicon DMG。
2. **发布**：`publish-release` 在所有构建任务和 CI 检查完成后运行。它生成 `SHA256SUMS.txt`，创建包含所有资产的 GitHub Release，然后运行 `scripts/generate-manifest.sh`。
3. **签名**：`generate-manifest.sh` 计算 DMG 和 Windows exe 的 SHA-256 摘要，使用 `UPDATE_SIGNING_KEY` 签名并写入 `manifest.json`。如果没有配置该 secret，此步骤会在 GitHub Release 创建之后失败。
4. **部署**：将 `manifest.json` 推送到 `gh-pages` 分支。GitHub Pages 必须托管该分支，否则清单 URL 无法访问。

## 在 UI 中读取状态

```rust
let snap = updater::snapshot(cx);
match &snap.status {
    UpdateStatus::Available { version, notes } => {
        // Show "Update available: v{version}" with notes
    }
    UpdateStatus::Error(err) => { /* show error */ }
    _ => {}
}
```

## 相关文档

- [通知](/zh/docs/notifications/)：更新提示如何投递给用户
- [快速开始](/zh/docs/getting-started/)：项目设置与结构概览
- [架构](/zh/docs/architecture/)：服务、全局状态与动作如何协同工作
- [Rust 桌面应用 CI/CD 指南](/blog/rust-desktop-ci-cd-guide/)：发布工作流
- [Rust 桌面应用分发](/blog/rust-desktop-app-distribution/)：打包、签名与公证
- [Rust 桌面安全指南](/blog/rust-desktop-security-guide/)：签名、验证与安全投递
