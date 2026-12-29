# docs: reference for people changing or shipping the app

| Document | Answers |
|---|---|
| [architecture.md](architecture.md) | How startup, state and data flow work, and why some dependencies are pinned |
| [decisions.md](decisions.md) | What was rejected, known limits, and what is untested |
| [features.md](features.md) | Which modules exist and which build has them |
| [cli.md](cli.md) | Every generator command, flag and exit code |
| [releasing.md](releasing.md) | How app and CLI releases work |
| [security.md](security.md) | Tokens, telemetry consent, update signing and local listeners |

`tla/` holds the TLA+ model of generator selection and rollback safety.

The public user guide is in `../web/src/content/docs/`. It holds the GPUI state and
rendering rules, so they are not repeated here.

## Check

`just docs-check` fails on a broken link or a path that no longer exists.
