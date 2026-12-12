# 29 - CLI and workflow reference docs

Status: implemented.

## 1. Goal

Give readers one reference for the scaffold generator CLI and the `just`
workflow. Today the commands are documented in fragments across the root
README, the generator README, `--help` output, and the `justfile` itself,
and parts of that text no longer match the code.

The concrete outcomes:

- `docs/cli.md` documents every `create-gpui-starter` subcommand, its
  flags, its exit codes, and the presets, checked against the source.
- `docs/cli.md` also groups the `just` recipes by workflow, so a reader
  does not need to read all 42 recipe bodies to find the right one.
- `tools/create-gpui-starter/README.md` describes the wiring the
  generator actually does, with no pending-integration list.
- `README.md` covers the generator commands and flags it omitted before
  and links to `docs/cli.md` instead of repeating the full reference.

## 2. Verified current state

Baseline citations in Section 2 refer to pre-PR `HEAD`.

| Fact | Evidence |
|---|---|
| No repo CLI reference exists yet | `docs/cli.md` does not exist |
| The generator surface is seven commands in one usage string | `tools/create-gpui-starter/src/cli.rs:28` |
| The root README documents `new`, `list`, `add`, `remove`, and `status` only | `README.md:34-41,71-85` |
| The root README omits `regen`, `wizard`/`--tui`, `--dry-run`, and `--json` | No hits for those strings in `README.md:71-88`; the surface is at `tools/create-gpui-starter/src/cli.rs:28` |
| The root README mentions only exit 3 | `README.md:76`; the full set is defined at `tools/create-gpui-starter/src/error.rs:18-29` |
| The generator README still lists integration as remaining work | `tools/create-gpui-starter/README.md:97-105` |
| The workspace `exclude` entry has already landed | `Cargo.toml:10` |
| Cfg-driven wiring has already landed in substance | `src/shell/page.rs:179`; `src/features/pages/mod.rs:4`; HashMap at `src/shell/root/app_root/state.rs:64` |
| Implicit `gpui` and `gpui-kit` base deps are already implemented | `tools/create-gpui-starter/src/render.rs:416-433` |
| Wiring modes text names files that do not exist in the root source | `tools/create-gpui-starter/README.md:73-87`; there is no `src/shell/registry.rs`, `src/services/command_table.rs`, or `src/app/module_init.rs` |
| Wiring modes text claims a per-file fallback | `tools/create-gpui-starter/README.md:86-87`; the code selects one mode at `tools/create-gpui-starter/src/render.rs:51-65` |
| The `justfile` has 42 recipes and no single cheat sheet in `docs/` | 42 recipe headers in `justfile`, confirmed with `just --list` |
| `web/` has a separate Starlight docs surface, not synced with repo `docs/` | `web/astro.config.mjs:69-122`; content under `web/content/docs/docs/`; compare `docs/architecture.md:1-3` with `web/content/docs/docs/architecture.md:1-6` |

## 3. Scope and non-goals

In scope: one new reference page, a refreshed generator README, the
missing generator coverage in the root README, and the registration of
this plan in `docs/plans/INDEX.md` Section 9.

Out of scope:

- No CLI behavior changes. No new subcommands, flags, or exit codes.
- No `justfile` changes. Recipes are documented as they are.
- No Rust source, `Cargo.toml`, or `modules.toml` changes.
- No `web/` changes. The Starlight site under
  `web/content/docs/docs/` is a separate surface with its own config in
  `web/astro.config.mjs`. It is not synced with repo `docs/`, and adding
  a web page for this reference is a separate follow-up, not part of
  this PR.

## 4. Deliverables

| Deliverable | Contents |
|---|---|
| `docs/cli.md` | New reference: all subcommands (`new`, `add`, `remove`, `list`, `status`, `regen`, `wizard`), shared and per-command flags, presets, confirmation, dry-run, and `--json` behavior, exit codes 0/1/2/3, wizard and `--tui` feature requirement, the `.create-gpui-starter.json` state and rollback model, `--source` resolution, worked examples, and a grouped cheat sheet for the 42 `just` recipes |
| `tools/create-gpui-starter/README.md` | Remove `## Integration remaining`; rewrite `## Wiring modes` to match `fallback_render_set` and the files the generator actually copies or renders, and rewrite `## Source selection` to match the code; add compact command, flags, and exit-codes tables; link to `docs/cli.md` |
| `README.md` | Add the omitted `regen`, `wizard`/`--tui`, `--dry-run`, and `--json` coverage and exit codes 0-3; link to both `docs/cli.md` and `tools/create-gpui-starter/README.md` |
| `docs/plans/29-cli-and-workflow-docs.md` and `docs/plans/INDEX.md` Section 9 | This plan, plus a follow-up registration paragraph matching the plan 28 entry above it |

`docs/cli.md` is the canonical full CLI and `justfile` reference.
`tools/create-gpui-starter/README.md` carries a compact commands,
flags, and exit-codes summary table for crate readers and links to
`docs/cli.md`. Root `README.md` stays short and links to both.

## 5. Verification and audit

Run the live binary and `just` instead of trusting saved output:

```sh
cargo run --manifest-path tools/create-gpui-starter/Cargo.toml \
  -p create-gpui-starter -- --help
cargo run --manifest-path tools/create-gpui-starter/Cargo.toml \
  -p create-gpui-starter -- list
just --list
git diff --check
```

Checks:

- Compare `--help` output with `USAGE` at
  `tools/create-gpui-starter/src/cli.rs:28` and with every command and
  flag named in `docs/cli.md`.
- Compare `just --list` output with the recipe groups and counts in
  `docs/cli.md`. The count is 42.
- Run a link check across the edited docs (`docs/cli.md`,
  `README.md`, `tools/create-gpui-starter/README.md`, this plan, and
  `docs/plans/INDEX.md`); every repo-relative file link in the edited
  docs resolves on disk (the pre-existing GitHub-relative `../../releases`
  link in `README.md` resolves on GitHub).
- Run an independent source-vs-docs audit: grep each documented
  command, flag, and exit code in `cli.rs` and `error.rs`, and each
  wiring claim in `render.rs`. Confirm the stale claims are gone: no
  `## Integration remaining` section, and no Wiring modes text that
  presents `registry.rs`, `command_table.rs`, or `module_init.rs` as
  root source files or claims a per-file fallback.
- Confirm the `INDEX.md` diff touches Section 9 only. The 27-plan count
  on line 3, the Section 2 catalog, the Section 3 DAG and batches, and
  the Section 7 tracking table are unchanged.

## 6. Acceptance

- `docs/cli.md` exists and covers all seven subcommands, the shared
  flags, exit codes 0/1/2/3, and the 42 `just` recipes grouped by
  workflow.
- `README.md` no longer omits `regen`, `wizard`/`--tui`, `--dry-run`,
  and `--json`, and states the full exit code set.
- `tools/create-gpui-starter/README.md` has no
  `## Integration remaining` section and its Wiring modes text matches
  `tools/create-gpui-starter/src/render.rs:51-65`.
- Exit code 2 is documented as one numeric code covering both usage
  errors and resolution refusals, per
  `tools/create-gpui-starter/src/error.rs:18-23`.
- No files under `web/` change in this PR.
- `git diff --check` is clean and every repo-relative file link in the
  edited docs resolves on disk (the pre-existing GitHub-relative
  `../../releases` link in `README.md` resolves on GitHub).
- The independent source-vs-docs audit finds no documented command,
  flag, exit code, or wiring claim that contradicts the source.

## 7. Decisions taken

1. **One canonical reference:** `docs/cli.md` is the canonical full
   CLI and `justfile` reference. `tools/create-gpui-starter/README.md`
   carries a compact commands, flags, and exit-codes summary table for
   crate readers and links to `docs/cli.md`. Root `README.md` stays
   short and links to both.
2. **Web docs are out of scope:** `web/` publishes a separate Starlight
   site from `web/content/docs/docs/` (`web/astro.config.mjs:69-122`).
   Repo `docs/` and that site are not synced. Publishing this reference
   on the web would need a new file there plus a sidebar entry, and is
   a separate follow-up.
3. **Docs current behavior only:** discrepancies found during the audit
   are documentation defects. This plan fixes the text; it does not
   add commands, flags, or recipes to match the text.
4. **Exit codes stay numeric:** 0 success, 1 io failure, 2 usage or
   resolution refusal, 3 hash-blocked edit. Code 2 is not split in the
   docs, because the binary does not split it.
5. **Status is implemented:** this plan is authored and executed in the
   same PR as its deliverables, following the plan 28 format.
