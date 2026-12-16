# QA Matrix

This matrix validates desktop boilerplate behavior across platforms. The wasm
target is covered by its own gates (`just wasm-check`, smoke-run via
`just wasm-serve`) and is not part of these manual passes.

## Core Startup And Lifecycle

| Case | macOS | Windows | Linux | Expected |
|---|---|---|---|---|
| App cold start | ☐ | ☐ | ☐ | Window opens, lifecycle reaches `Running` |
| Graceful quit | ☐ | ☐ | ☐ | Lifecycle enters `ShuttingDown`, tasks cancelled, app exits cleanly |
| Panic capture smoke test | ☐ | ☐ | ☐ | Panic summary appears in diagnostics/logs |

## Routing / Deep Links / Single Instance

| Case | macOS | Windows | Linux | Expected |
|---|---|---|---|---|
| Internal navigation | ☐ | ☐ | ☐ | Sidebar/launcher/menu navigate to same routes |
| Deep link parse valid | ☐ | ☐ | ☐ | `gpui-starter://settings` opens Settings |
| Deep link parse invalid | ☐ | ☐ | ☐ | Error logged, app does not crash |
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
| Secure storage set/get/delete | ☐ | ☐ | ☐ | Operations succeed or degrade with clear reason |
| Storage boot migration | ☐ | ☐ | ☐ | SQLite schema initialized and version visible |
| Telemetry mode switch | ☐ | ☐ | ☐ | Disabled/local/remote mode reflected in diagnostics |
| Secure storage unavailable path | ☐ | ☐ | ☐ | Unavailable backend degrades with visible reason |

## Observability

| Case | macOS | Windows | Linux | Expected |
|---|---|---|---|---|
| File logging enabled | ☐ | ☐ | ☐ | Log path/file prefix visible in diagnostics |
| Capability registry | ☐ | ☐ | ☐ | Degraded states include reason/error |
| Command availability | ☐ | ☐ | ☐ | Disabled reason visible in diagnostics |
| Open logs folder | ☐ | ☐ | ☐ | System file manager opens app log directory |

## Accessibility

| Case | macOS | Windows | Linux | Expected |
|---|---|---|---|---|
| Keyboard-only traversal | ☐ | ☐ | ☐ | Full nav and actions without mouse |
| Focus visibility | ☐ | ☐ | ☐ | Active focus always visible |
| Menu accessibility smoke | ☐ | ☐ | ☐ | Standard menu commands reachable |

## Automation Gates

Per-package gates only (never `--workspace --all-features` as a universal gate; see `AGENTS.md`). `just fmt` is the write-mode variant of the fmt check.

```sh
cargo fmt -p gpui-starter -p gpui-auth -p collab-protocol -p collab-server -p gpui-starter-full -p gpui-starter-simple --check
cargo clippy -p gpui-starter --all-features -- -D warnings
cargo clippy -p gpui-auth -- -D warnings
cargo clippy -p collab-protocol -- -D warnings
cargo clippy -p collab-server -- -D warnings
cargo test -p gpui-starter --all-features
cargo test -p gpui-auth
cargo test -p collab-protocol
cargo test -p collab-server
just gen-check
just gen-test
```

- `just wasm-check` (nightly `wasm32-unknown-unknown` check of the lib)
