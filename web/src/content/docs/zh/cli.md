---
title: "gpui-starter：GPUI 项目生成器"
label: 项目生成器
description: "使用 gpui-starter 生成 Rust GPUI 桌面项目。了解安装方式、选择预设、增删模块以及它如何保护你的本地修改。"
---

`gpui-starter` 项目生成器会从模板源码生成一个新项目。你只需选择预设和附加模块，它就只会复制对应的文件、依赖、语言键和页面。

## 安装生成器

预编译二进制文件无需 Rust 即可安装，覆盖 x86_64 和 ARM64 架构的 macOS、Linux 与 Windows。生成的项目是 Rust 项目，因此构建时需要[入门指南](/zh/docs/getting-started/)中的工具链。

### cargo-binstall

下载预编译二进制文件。需要 [cargo-binstall](https://github.com/cargo-bins/cargo-binstall)。

```bash
cargo binstall gpui-starter
```

再次运行同一命令即可更新。

### npm

使用预编译二进制文件创建 `my-app`。需要 Node.js 18 或更高版本。

```bash
npx gpui-starter@latest new my-app
```

`@latest` 每次都会拉取最新版本。`npx` 不会将 `gpui-starter` 添加到 `PATH`，因此其他命令需要写作 `npx gpui-starter@latest <command>`。如需全局安装，请运行 `npm install -g gpui-starter`。

### Bun

```bash
bun install -g gpui-starter
```

安装后的命令需要 Node.js 18 或更高版本。如果没有 Node.js，请运行 `bunx --bun gpui-starter@latest new my-app`。再次运行安装命令即可更新。

### Shell 脚本（macOS 和 Linux）

```bash
curl -fsSL https://gpui-starter.freeoxide.com/install.sh | sh
```

安装到 `~/.local/bin`。再次运行脚本即可更新。

### PowerShell（Windows）

```powershell
irm https://gpui-starter.freeoxide.com/install.ps1 | iex
```

安装到 `%LOCALAPPDATA%\Programs\gpui-starter-cli`。再次运行脚本即可更新。

### cargo install

从源码构建，需要 Rust。在 Linux 上，请先安装 `clang` 和 `libgtk-4-dev`。

```bash
cargo install gpui-starter --locked
```

再次运行同一命令即可更新。

### 二进制文件包含什么

模板源码已编译进二进制文件，因此生成项目不需要联网或克隆仓库。首次在项目中运行 `cargo run` 时仍会下载依赖。

从本地克隆运行：

```bash
cargo run --manifest-path tools/cli/Cargo.toml -p gpui-starter -- new my-app
```

## 创建项目

```bash
gpui-starter new my-app --preset minimal --features music,canvas
cd my-app
cargo run
```

项目会写入 `./my-app`。`new` 会拒绝写入非空目录。使用 `--project DIR` 可指定其他目标目录。

工具链和系统包列在[入门指南](/zh/docs/getting-started/)中。

| 预设 | 模块数 | 页面数 |
|--------|---------|-------|
| `minimal` | 5 | 4：Home、Settings、About、Error Playground |
| `standard`（默认） | 16 | 9 |
| `full` | 41 | 25 |

`--features` 接受以逗号分隔的模块 ID。所选模块依赖的其他模块会自动包含。`minimal` 预设仅包含英文语言文件；添加 `locale-zh` 可加入简体中文。

## 添加与移除模块

在生成的项目内运行以下命令：

```bash
gpui-starter list
gpui-starter add music canvas
gpui-starter remove music
gpui-starter status
```

- `add` 会自动拉取所需依赖模块。
- 如果仍有已选模块依赖你要移除的模块，`remove` 会拒绝执行。传入 `--with-dependents` 可一并移除依赖方。
- 核心模块无法移除。
- `regen` 使用已安装生成器内嵌的源码，按保存的模块列表重写项目。要获取上游更新，请[更新生成器](#安装生成器)，或传入 `--source PATH` 指定本地检出目录。在 gpui-starter 仓库检出目录内时，生成器会使用该检出目录的源码。

## 生成器如何保护你的修改

生成器会将生成文件的 SHA-256 哈希保存在 `.gpui-starter.json` 中。`Cargo.lock` 归你所有，不受追踪。如果某条命令将覆盖或删除你修改过的文件，它会以退出码 3 中止且不做任何改动。退出码 3 也适用于缺失、为符号链接或不可读的受追踪文件。`--force` 会丢弃你对这些文件的修改。

使用 `--dry-run` 预览任何变更。写入文件的命令在终端中会请求确认；没有终端或使用 `--json` 时，请传入 `--yes` 或 `--dry-run`，否则命令将以退出码 2 退出。

用于脚本或编程代理：

```bash
gpui-starter add music --project my-app --dry-run --json
gpui-starter add music --project my-app --yes
```

## 桌面应用

生成器附带桌面应用。需要 macOS 14、Windows 10（1809），或带 GTK 4.14 的 Linux（Ubuntu 24.04）及更高版本：

```bash
gpui-starter app
```

它会询问名称、目录、预设和模块，然后创建项目。在已生成的项目内运行它可修改该项目的模块。

## 交互式选择器

不带参数运行生成器即可打开选择器：

```bash
gpui-starter
```

新项目默认命名为 `my-app`。如需指定名称：

```bash
gpui-starter wizard my-app
```

新项目会先填写名称、Bundle ID 和图标，按回车键进入模块列表。在列表中，方向键移动，空格键切换模块，回车键直接应用且不再二次确认，按 `q` 或 Esc 退出。在 `--no-default-features` 构建中，`wizard` 会以退出码 2 退出。

[完整参考文档](https://github.com/freeoxide/gpui-starter/blob/master/docs/cli.md)涵盖了所有标志、JSON 输出和退出码。[模块列表](https://github.com/freeoxide/gpui-starter/blob/master/docs/features.md)列出了每个模块包含的内容。
