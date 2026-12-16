---
title: Documentation
description: Build production-ready desktop apps with Rust and GPUI. Themes, i18n, forms, SQLite, auto-updater, and more.
template: splash
hero:
  title: gpui-starter
  tagline: Build desktop apps with Rust and GPUI. Themes, i18n, forms, and launcher out of the box.
  actions:
    - text: Get Started
      link: /docs/getting-started/
      icon: right-arrow
    - text: GitHub
      link: https://github.com/freeoxide/gpui-starter
      icon: github
      variant: secondary
---

## What is gpui-starter

gpui-starter is a Rust boilerplate for [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), the GPU-accelerated UI framework that powers the Zed editor. It ships with the things you would end up building anyway: multi-page navigation, 24 themes with hot-reload, i18n in English and Chinese, form validation, a Cmd+K command launcher, macOS system tray (platform-pack feature), SQLite persistence, secure storage via the OS keyring, update checks against a signed manifest (updater feature), crash reporting, and accessibility through AccessKit.

You get a working app in `cargo run`, not a "hello world" label.

## Quick start

```bash
git clone https://github.com/freeoxide/gpui-starter.git gpui-app
cd gpui-app
cargo run
```

The app window opens with nine pages: Home, Form, Settings, Notifications, Diagnostics, Query Playground, Error Playground, About, and Sign In. Edit any page in `src/` and save to see changes reflected on rebuild. See the [getting started guide](/docs/getting-started/) for prerequisites and project structure.

## Feature overview

### Navigation and routing

Multi-page sidebar navigation with type-safe route definitions. Each route maps to a render function, and the sidebar highlights the active page automatically. See [routing](/docs/routing/) for the route registry pattern.

### Themes

24 built-in themes loaded from JSON files in `themes/`. Hot-reload watches the directory and applies changes without restarting. Catppuccin Mocha, Ayu Dark, Gruvbox Dark, and 21 others ship by default. Read the [themes guide](/docs/themes/) for adding custom themes.

### Internationalization

English and Chinese (zh-CN) translations managed by rust-i18n. Translation files live in `locales/` as YAML; message ids resolve at runtime, and an invalid id falls back to the id string. See [i18n configuration](/docs/i18n/) for the setup.

### Form validation

Built on gpui-form and koruma. Define validation rules as Rust structs and get inline error messages, field-level dirty tracking, and submit handling. The [forms documentation](/docs/forms/) covers the full API.

### Command launcher

Press **Cmd+K** to open a Spotlight-style search overlay. It fuzzy-matches across all registered actions and dispatches the selected one. You can register custom commands through the action registry. See the [command launcher docs](/docs/command-launcher/) for registration and customization.

### Data persistence

SQLite via rusqlite, embedded in-process. Migrations run on startup. The storage layer handles CRUD for settings, notification history, and app state. For sensitive data like tokens and credentials, the [secure storage](/docs/secure-storage/) module uses the OS keyring (macOS Keychain, Linux kernel keyutils, Windows Credential Manager).

### Auto-updater and crash reporting

The updater (behind the `updater` feature) checks a remote endpoint for new versions and notifies when one is available; applying an update consumes a pre-signed swap marker placed by your release pipeline. Crash reports capture panic backtraces and write them to a local directory for diagnostics. See the [architecture overview](/docs/architecture/) for how both subsystems are wired.

### Notifications

Desktop notifications with inline history, dismiss/retry actions, and persistence across restarts. Covered in the [notifications guide](/docs/notifications/).

### Accessibility and testing

AccessKit provides screen reader support and semantic tree generation. The [testing guide](/docs/testing/) covers unit tests for views and integration patterns.

## Documentation pages

| Page | What it covers |
|------|---------------|
| [Getting Started](/docs/getting-started/) | Prerequisites, quick start, project structure |
| [Architecture](/docs/architecture/) | GPUI API patterns, entity management, globals, subscriptions |
| [Routing](/docs/routing/) | Route registry, sidebar, active page tracking |
| [Themes](/docs/themes/) | Built-in themes, hot-reload, custom theme format |
| [i18n](/docs/i18n/) | rust-i18n setup, adding languages, runtime message resolution |
| [Forms](/docs/forms/) | Validation rules, error display, submit handling |
| [Command Launcher](/docs/command-launcher/) | Cmd+K overlay, fuzzy search, action registry |
| [Secure Storage](/docs/secure-storage/) | OS keyring integration, credential management |
| [Notifications](/docs/notifications/) | Desktop notifications, history, persistence |
| [Testing](/docs/testing/) | Unit and integration test patterns for GPUI views |
| [Performance](/docs/performance/) | Profiling, render optimization, frame-time debugging |

## Learn more from the blog

- [Hello World GPUI Tutorial](/blog/hello-world-gpui-tutorial/) if you are new to GPUI concepts
- [Scaling a GPUI Prototype to Production](/blog/scaling-gpui-prototype-to-production/) for architectural decisions at scale
- [Theme System Deep Dive](/blog/theme-system-deep-dive/) for how the theme engine works internally
- [Building a Command Launcher in GPUI](/blog/building-command-launcher-gpui/) for the full Cmd+K implementation walkthrough
