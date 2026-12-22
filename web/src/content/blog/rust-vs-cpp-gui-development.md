---
title: "Rust vs C++ for GUI development: Qt or a Rust toolkit?"
description: "Rust and C++ compared for desktop GUI work: memory safety, Qt widgets against Rust toolkits, build tools, licensing, C interop and performance."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, C++, GUI]
draft: false
---

Choose C++ with Qt if you need a mature widget set, printing, or an existing C++ codebase. Choose Rust if memory and thread safety matter more and a younger toolkit covers the widgets you need. Both compile to native code, so language speed is rarely the deciding factor for a GUI.

| | C++ with Qt 6 | Rust |
|---|---|---|
| Memory safety | Conventions, smart pointers, sanitizers | Enforced by the compiler outside `unsafe` |
| Data races | Possible | Prevented in safe code |
| Widgets | Broad and mature | Varies by toolkit |
| Build | CMake plus a package manager | Cargo |
| Using C++ libraries | Direct | Needs bindings |
| Toolkit license | LGPLv3, GPLv3 or commercial | Mostly MIT or Apache-2.0 |

## Memory safety in UI code

UI code is full of callbacks that can outlive the object they refer to. In C++, a lambda that captures a raw pointer to a deleted widget is a use-after-free. Qt reduces the risk by disconnecting signals when a receiver `QObject` is destroyed, but only if you pass that receiver as the context object.

Safe Rust rejects dangling references at compile time. GUI toolkits still need shared, long-lived objects, so they use handles. In GPUI, a callback can hold a weak handle and must deal with the object being gone:

```rust
let weak = cx.weak_entity();
cx.spawn(async move |_, cx| {
    if weak.update(cx, |view, cx| view.refresh(cx)).is_err() {
        tracing::debug!("view closed before the update");
    }
})
.detach();
```

This does not remove every bug. You can still leak memory through reference cycles, panic, or update the wrong state. The borrow checker also makes parent-and-child object graphs awkward, which is why these toolkits use handles.

## Concurrency

[Safe Rust guarantees the absence of data races](https://doc.rust-lang.org/nomicon/races.html), though not deadlocks or other race conditions. Sharing mutable data between threads requires a type such as `Mutex`:

```rust
use std::sync::{Arc, Mutex};

let results = Arc::new(Mutex::new(Vec::new()));
let worker = Arc::clone(&results);

std::thread::spawn(move || {
    worker.lock().unwrap().push(42);
});
```

Without the `Mutex`, this would not compile. In C++ the equivalent mistake compiles, and you rely on review and ThreadSanitizer.

## Qt vs Rust GUI toolkits

Qt has decades of widgets, model/view classes, printing, accessibility and documentation. A sortable table takes a few lines:

```cpp
auto *model = new QStandardItemModel(this);
model->setHorizontalHeaderLabels({"Name", "Value"});

auto *table = new QTableView(this);
table->setModel(model);
table->setSortingEnabled(true);
```

No Rust toolkit matches that breadth, but the gap depends on the widget. [gpui-component](https://docs.rs/crate/gpui-component/1.0.0) has virtualized tables, charts, a dock layout and a code editor for GPUI. Check your list before you decide. [GPUI vs egui vs iced](/blog/gpui-vs-egui-vs-iced/) and the [Rust GUI frameworks comparison](/blog/rust-gui-frameworks-comparison-2026/) cover the main toolkits.

## Build systems

A Qt project usually uses CMake and an installed or packaged Qt:

```cmake
find_package(Qt6 REQUIRED COMPONENTS Widgets)
target_link_libraries(myapp PRIVATE Qt6::Widgets)
```

Cargo handles building and dependencies together:

```toml
[dependencies]
gpui-kit = "1.0.0"
rusqlite = { version = "0.32", features = ["bundled"] }
```

Cargo does not remove platform requirements. A GPUI app on Linux still needs system packages, including the Vulkan loader, and crates that wrap C code need a C compiler. Large Rust GUI projects also compile slowly.

## Rendering performance

Qt has two paths. [Qt Widgets uses a software renderer, and Qt Quick draws through Vulkan, Metal, Direct3D or OpenGL](https://doc.qt.io/qt-6/topics-graphics.html). GPUI draws with Metal, Direct3D 11 or wgpu. We found no controlled comparison of the same app in Qt and GPUI. Layout, text and list virtualization usually matter more than the language.

## Using existing C and C++ libraries

C++ calls C and C++ libraries directly. Rust can call C through FFI, often with `bindgen`, but the calls are `unsafe` and need a wrapper. C++ APIs are harder and usually need `cxx` or a C shim. If your product is mostly an existing C++ engine, this may settle the question.

## Licensing

[Qt is available under LGPLv3, GPLv3 and commercial terms](https://doc.qt.io/qt-6/licensing.html), and some modules are GPL or commercial only. Check the modules you use. GPUI is Apache-2.0.

## Which should you choose?

Choose C++ and Qt for complex form and table apps, existing Qt teams, printing, or large C++ dependencies. Choose Rust for new tools with heavy background work, or where memory-safety bugs would be costly.

You can also mix them: keep a C++ core behind a C interface and write the new UI in Rust, or call a Rust library from a Qt app.

## Try a Rust desktop app

[GPUI Starter](https://github.com/freeoxide/gpui-starter) is a template for GPUI desktop apps. Install the generator and create a project (GPUI Starter pins the toolchain `nightly-2026-10-31`):

```sh
rustup toolchain install nightly-2026-10-31
cargo +nightly-2026-10-31 install --git https://github.com/freeoxide/gpui-starter create-gpui-starter --locked
create-gpui-starter new my-app
cd my-app
cargo +nightly-2026-10-31 run
```

The default `standard` preset has 9 pages, 24 theme files, English and Simplified Chinese through rust-i18n, validated forms, a command launcher and SQLite storage. The tray (`platform-pack`, macOS and Windows) and the updater (`updater`) are opt-in modules. See [Getting started](/docs/getting-started/) and the [CLI reference](/docs/cli/).
