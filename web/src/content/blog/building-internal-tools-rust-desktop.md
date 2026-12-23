---
title: "Internal tools in Rust: when a desktop app fits"
description: "When to build an internal company tool as a Rust desktop app instead of a web app, with an example, deployment options, security limits and tradeoffs."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, internal-tools, desktop]
draft: false
---

Build an internal tool as a desktop app when it needs local files, hardware, offline use or a global shortcut. For a form over a database that people use from any device, a web app is easier to deploy and update. Rust with GPUI suits the first group: one native app, no browser runtime to bundle, and builds for macOS, Windows and Linux.

## Choose desktop or web

| Need | Better fit |
|---|---|
| Read or write local files, folders or devices | Desktop |
| Work without a network connection | Desktop |
| Run in the background, open with a shortcut | Desktop |
| Large tables that must scroll and filter locally | Desktop |
| Access from phones or unmanaged devices | Web |
| Several releases a day, no install step | Web |
| A team that only knows web development | Web |

Typical desktop cases are log and packet viewers, warehouse stations with scanners or label printers, file import and cleanup tools, and support tools that query several systems.

## Example: an inventory lookup

An inventory tool has a search field, a table, and a local copy of the catalog so it works when the network is down.

1. **Startup:** open the local SQLite database and show its contents at once.
2. **Sync:** fetch changes since the last sync on the Tokio runtime, and write them in one transaction.
3. **Search:** query SQLite on the background executor, and replace the previous search task on each change.
4. **Display:** show rows in gpui-component's `DataTable`, with the time of the last sync visible.

The search step looks like this:

```rust
fn search(&mut self, query: String, cx: &mut Context<Self>) {
    let store = self.store.clone();
    self.search_task = Some(cx.spawn(async move |this, cx| {
        cx.background_executor()
            .timer(Duration::from_millis(150))
            .await;
        let rows = cx
            .background_executor()
            .spawn(async move { store.search(&query) })
            .await;
        this.update(cx, |this, cx| {
            this.set_rows(rows);
            cx.notify();
        })
        .ok();
    }));
}
```

`store` is your own type around a SQLite connection. Assigning `search_task` drops the earlier task, which cancels its timer, so only the last keystroke in a burst runs a query.

Keep writes on the server's side of the boundary. If two people can edit the same record offline, you need a conflict rule before you need a UI.

## What GPUI Starter gives you

The default build includes themes, settings, a [command launcher](/docs/command-launcher/), [forms](/docs/forms/), sign-in, [notifications](/docs/notifications/), a [diagnostics page](/docs/diagnostics/), SQLite and OS keyring storage. The tray (macOS and Windows) and the updater are opt-in features, `platform-pack` and `updater`.

The `gpui-starter` generator makes a smaller project with only the modules you choose. See the [project generator reference](/docs/cli/).

## Get it onto company machines

You can build once per platform and hand the file to your device management system. The packaging scripts in `scripts/` produce a DMG, `.deb`, `.rpm`, AppImage, Flatpak, a Windows zip and an Inno Setup installer.

- **macOS:** sign with a Developer ID certificate and notarize, or users see a Gatekeeper block on a downloaded app.
- **Windows:** the template's builds are unsigned. Sign them with your organization's certificate.
- **Linux:** the release build targets glibc 2.39, the version in Ubuntu 24.04. Build on an older system if your machines run one.

[Distributing a Rust desktop app](/blog/rust-desktop-app-distribution/) covers each step.

Plan updates before the first release. The template's updater checks a manifest and tells the user that a version exists. It does not download it. For managed machines, the management system is usually the better update channel. See [auto-updater](/docs/auto-updater/).

## Security limits

An installed app runs on a machine you do not fully control, so the server must check every request.

- **Do not put shared secrets in the binary.** Anyone with the file can extract them. Use per-user sign-in, and keep the token in the OS keyring. See [secure storage](/docs/secure-storage/).
- **Do not connect to a production database from the client.** Put an API in between, so you can authorize and log each action.
- **SQLite files are not encrypted.** The template uses `rusqlite` with the `bundled` feature, which is plain SQLite. Rely on disk encryption, or switch to a SQLCipher build if the data needs it.
- **Rust's memory safety covers one class of bug.** It does nothing about missing authorization, logged tokens or an old dependency. Run `cargo audit` in CI.

## Costs to expect

- Release builds and CI for three platforms take longer than a web deploy.
- Old versions stay in use, so the API has to support them for a while.
- Rust and GPUI have a learning curve for a team that has used neither.
- The template has known [accessibility gaps](/blog/rust-desktop-accessibility-guide/), which matters if your organization has accessibility requirements.

## Related pages

- [Getting started](/docs/getting-started/)
- [Rust desktop security guide](/blog/rust-desktop-security-guide/)
- [Architecture](/docs/architecture/)
