# QA Matrix

Manual pass for desktop behavior on macOS, Windows and Linux. The wasm target has its own gates (`just wasm-check`, and `just wasm-serve` for a browser smoke run) and is not part of these passes.

## Core Startup And Lifecycle

| Case | macOS | Windows | Linux | Expected |
|---|---|---|---|---|
| App cold start | ☐ | ☐ | ☐ | Window opens, lifecycle reaches `Running` |
| Graceful quit | ☐ | ☐ | ☐ | Lifecycle enters `ShuttingDown`, app exits cleanly |
| Panic capture smoke test | ☐ | ☐ | ☐ | Panic summary appears in diagnostics or logs |

## Routing / Deep Links / Single Instance

| Case | macOS | Windows | Linux | Expected |
|---|---|---|---|---|
| Internal navigation | ☐ | ☐ | ☐ | Sidebar, launcher and menu open the same routes |
| Deep link parse valid | ☐ | ☐ | ☐ | `gpui-starter://settings` opens Settings |
| Deep link parse invalid | ☐ | ☐ | ☐ | Error is reported, app does not crash |
| Second-instance forwarding | ☐ | ☐ | ☐ | Second launch forwards payload and exits |

## Notifications (Local + In-App)

| Case | macOS | Windows | Linux | Expected |
|---|---|---|---|---|
| Test local notification | ☐ | ☐ | ☐ | Native delivery attempt logged |
| Notification inbox persistence | ☐ | ☐ | ☐ | Inbox survives relaunch |
| Action/reply fallback | ☐ | ☐ | ☐ | Unsupported features degrade safely with logs |

## Runtime Boundaries

| Case | macOS | Windows | Linux | Expected |
|---|---|---|---|---|
| Connectivity probe | ☐ | ☐ | ☐ | State updates online/offline with error detail |
| Secure storage set/get/delete | ☐ | ☐ | ☐ | Operations succeed or degrade with a clear reason |
| Storage boot migration | ☐ | ☐ | ☐ | SQLite schema initialized and version visible in diagnostics |
| Telemetry mode switch | ☐ | ☐ | ☐ | Disabled, LocalOnly or Remote mode reflected in diagnostics |
| Secure storage unavailable path | ☐ | ☐ | ☐ | Unavailable backend degrades with visible reason |

## Observability

| Case | macOS | Windows | Linux | Expected |
|---|---|---|---|---|
| File logging enabled | ☐ | ☐ | ☐ | Log path/file prefix visible in diagnostics |
| Capability registry | ☐ | ☐ | ☐ | Degraded states include reason/error |
| Command availability | ☐ | ☐ | ☐ | Disabled reason visible in diagnostics |
| Open logs folder | ☐ | ☐ | ☐ | System file manager opens app log directory |

## Accessibility

Keyboard traversal and focus visibility are covered by the [accessibility checklist](accessibility-checklist.md).

| Case | macOS | Windows | Linux | Expected |
|---|---|---|---|---|
| Menu accessibility smoke | ☐ | ☐ | ☐ | Standard menu commands reachable |

## Automation Gates

Per-package gates only. Do not use `--workspace --all-features` as a gate; the rules are in [CONTRIBUTING.md](../CONTRIBUTING.md#quality-gates).
`just clippy` and `just test` run the per-package clippy and test commands.

```sh
cargo fmt -p gpui-starter -p gpui-auth -p collab-protocol -p collab-server -p gpui-starter-full -p gpui-starter-simple --check
just clippy
just test
just gen-check
just gen-test
just wasm-check
```

`just fmt` rewrites files; the `--check` line above is the format check. `just wasm-check` uses the pinned nightly, `nightly-2026-10-31`.
