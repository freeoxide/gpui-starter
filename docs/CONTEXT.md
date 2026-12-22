# docs: reference for people changing or shipping the app

| Document | Answers |
|---|---|
| [architecture.md](architecture.md) | How startup, state and data flow work, and why some dependencies are pinned |
| [gpui-architecture.md](gpui-architecture.md) | Where state lives in GPUI, and who owns it |
| [gpui-performance.md](gpui-performance.md) | How to keep rendering cheap |
| [decisions.md](decisions.md) | What was rejected, known limits, and what is untested |
| [features.md](features.md) | Which modules exist and which build has them |
| [demo-matrix.md](demo-matrix.md) | Which builds CI checks, and crates banned from lean builds |
| [cli.md](cli.md) | Every generator option and just recipe |
| [releasing.md](releasing.md) | How app and CLI releases work |
| [security.md](security.md) | Tokens, telemetry consent, update signing and local listeners |
| [accessibility-checklist.md](accessibility-checklist.md) | What a screen reader and keyboard must be able to do |
| [qa-matrix.md](qa-matrix.md) | Manual test passes |
| [migration-0.2-to-0.3.md](migration-0.2-to-0.3.md) | What to change when upgrading from 0.2 |

`tla/` holds the TLA+ models of the generator. `ModuleCatalog.tla` is generated
from `modules.toml` by `scripts/gen-tla-catalog.py`.

The public user guide is separate: `../web/src/content/docs/`.

## Check

`just docs-check` fails on a broken link or a path that no longer exists.
`tests/qa_docs.rs` and `tests/qa_a11y.rs` read the two checklists.
