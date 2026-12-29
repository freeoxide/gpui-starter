# AGENTS.md: where things are and which rules always apply

GPUI Starter is a Rust desktop app template on GPUI, a generator that builds
smaller apps from it, and a website. `CLAUDE.md` is a symlink to this file.

## Where to go

| Task | Read first |
|---|---|
| Change the app | [src/CONTEXT.md](src/CONTEXT.md): layers and import rules |
| Add a page, command, theme or locale | [CONTRIBUTING.md](CONTRIBUTING.md#how-to-add-things) |
| Check work, open a PR | [CONTRIBUTING.md](CONTRIBUTING.md#quality-gates) |
| Change module selection | `modules.toml`, then [docs/features.md](docs/features.md) |
| Change the generator | [tools/cli/README.md](tools/cli/README.md) |
| Change sign-in internals | [crates/gpui-auth/README.md](crates/gpui-auth/README.md) |
| Run or change a demo | [demo/README.md](demo/README.md) |
| Build, package or release | [scripts/CONTEXT.md](scripts/CONTEXT.md) |
| Change the browser build | [wasm/CONTEXT.md](wasm/CONTEXT.md) |
| Change the website | [web/CONTEXT.md](web/CONTEXT.md) |
| Find any other document | [docs/CONTEXT.md](docs/CONTEXT.md) |

## Rules

These stay here because every agent loads this file.

- **Comments:** the standard is zero. The one exception is a single
  `why:` line for a fact outside this code (an OS, crate, compiler or file format)
  without which a good engineer would break it. Put units, ranges and
  invariants in names, types and tests. Keep `SAFETY:` notes.
- **Prose:** direct and factual, in docs and commits alike. No filler, no
  "seamless", "leverage" or "delve", no "not just X, it's Y", few em dashes.
- **Docs:** one home per fact, and link to it. Plans, surveys and status notes
  do not go in the repo. Choices the code cannot explain go in
  [docs/decisions.md](docs/decisions.md).
- **Dead code:** delete it, and remove unused dependencies.
- **Abstractions:** write the second implementation when the second use exists.
- **Imports:** a layer imports only from itself and the layers listed above it in `src/CONTEXT.md`. `tests/architecture.rs`
  checks this.
- **Gates:** run each package on its own. `--workspace --all-features` hides
  missing dependencies.
- **Commits:** Conventional Commits, subject under 72 characters, body says why.
- **Style:** match the neighbouring files.
