---
title: "Fluent in Rust: when to use it over rust-i18n"
description: "Use Mozilla's Fluent from Rust with fluent-bundle: .ftl messages, plural selectors and arguments, and how it compares with YAML keys in rust-i18n."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, i18n, Fluent]
draft: false
---

Use [Project Fluent](https://projectfluent.org/) when translations need plural, gender or other grammar rules that should live in the translation file. Use `rust-i18n` when your strings are labels and simple placeholders.

**gpui-starter does not use Fluent.** It uses `rust-i18n` with YAML files. For that setup, read the [Rust i18n tutorial](/blog/i18n-rust-desktop-tutorial/). This post is for projects choosing between the two.

## Fluent vs rust-i18n

| | Fluent | rust-i18n |
|---|---|---|
| File format | `.ftl` | YAML, JSON or TOML |
| Placeholders | `{ $name }` | `%{name}` |
| Plural rules | In the message, by CLDR category | None; you choose the key in Rust |
| Gender and other variants | Selectors in the message | One key per variant |
| Lookup | You own a bundle per locale | Global `t!` macro |
| Embedding | You choose, for example `include_str!` | Done by the `i18n!` macro |

## Write messages in .ftl

```ftl
settings-title = Settings
intro = Welcome, { $name }.
```

A selector picks a variant from the value of an argument. For numbers, the keys are plural categories, and Fluent works out which category a number belongs to in that language:

```ftl
unread =
    { $count ->
        [one] You have one unread message.
       *[other] You have { $count } unread messages.
    }
```

The asterisk marks the default variant, which [every selector must have](https://projectfluent.org/fluent/guide/selectors.html). Simplified Chinese needs no selector at all, and the Rust code does not change:

```ftl
unread = 你有 { $count } 条未读消息
```

String arguments work the same way. The caller passes `$gender` and the translator decides whether it matters:

```ftl
greeting =
    { $gender ->
        [feminine] Bienvenida, { $name }
        [masculine] Bienvenido, { $name }
       *[other] Hola, { $name }
    }
```

## Format a message from Rust

[`fluent-bundle`](https://docs.rs/fluent-bundle/latest/fluent_bundle/) is the low-level crate from the Fluent project. This example follows its documentation for version 0.16:

```toml
[dependencies]
fluent-bundle = "0.16"
unic-langid = { version = "0.9", features = ["macros"] }
```

```rust
use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use unic_langid::langid;

fn main() {
    let source = "intro = Welcome, { $name }.".to_string();
    let resource = FluentResource::try_new(source).expect("valid FTL");

    let mut bundle = FluentBundle::new(vec![langid!("en-US")]);
    bundle.add_resource(resource).expect("no duplicate message ids");

    let mut args = FluentArgs::new();
    args.set("name", "Alice");

    let message = bundle.get_message("intro").expect("message exists");
    let pattern = message.value().expect("message has a value");
    let mut errors = vec![];
    let text = bundle.format_pattern(pattern, Some(&args), &mut errors);
    println!("{text}");
}
```

Fluent wraps each inserted value in invisible Unicode isolation marks (U+2068 and U+2069), so that right-to-left and left-to-right text can mix. A test that compares the output with a plain string fails unless it includes them.

## Handle missing messages

`get_message` returns an `Option`. One bundle holds one locale, so falling back to English is your code's job: look in the current bundle, then the English one, then return the message id. Formatting problems such as a missing argument are pushed into `errors` and do not stop the output. Log them.

None of this is checked at compile time when you call `fluent-bundle` directly. Parse every `.ftl` file in a test and compare the message ids between locales.

## Typed messages with es-fluent

[`es-fluent`](https://docs.rs/es-fluent/latest/es_fluent/) adds derive macros on top of Fluent, so messages are Rust types instead of string ids. Its API has changed between minor versions, so follow the docs for the version you install.

`es-fluent-*` crates may appear in a gpui-starter build as dependencies of other crates. The app does not call them.

## What Fluent costs

- Translators have to learn selectors and indentation rules. Check that your translation tool supports `.ftl`.
- You write the locale loading, fallback and switching that `rust-i18n` provides.
- For one or two languages with simple strings, that work buys little.

In a GPUI app, runtime switching works the same way with either library: change the active locale, then call `cx.refresh_windows()` so every view looks its strings up again.
