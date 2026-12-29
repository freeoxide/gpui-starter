---
name: brand-ui
description: Discover, compose, optimize, and verify @hmziqrs/brand-* UI components with the hmziq-brand CLI before writing or editing Astro or Svelte UI. Use whenever building or modifying any page, section, card, hero, footer, navigation bar, modal, form, docs page, Ask AI bar, shader surface, or social image in a project that uses @hmziqrs/brand-*, or when fixing brand-check visual/token/layout findings — even if the user only asks to "add a section", "style this page", or "create a component".
---

# Brand UI

Query the bundled registry first, compose the single kit piece built for the job, keep the runtime lean, and verify with automated checks plus opened screenshots.

## Reference Routing

| Working on                                                                                          | Read                                 |
| --------------------------------------------------------------------------------------------------- | ------------------------------------ |
| Tokens, closed scales, concentric radii, zero motion, glass/materials, layout, OG, i18n, comments   | `references/design-and-layout.md`    |
| Built-in icons, `brandLucide`, lazy Shiki/Three/shaders, `client:visible` / `<template>`, `@source` | `references/performance-patterns.md` |
| Full site setup, migration, upgrades, CI/CD, Cloudflare Workers, or multi-phase sub-agent rollout   | `brand-migrate` skill                |

## 1. Discover Before Writing Markup

Never guess component names, open kit barrels, or read `pieces.json` directly — the bundled CLI is offline and flags deprecated or rejected pieces:

```sh
bunx hmziq-brand find "<need>" --compact
bunx hmziq-brand find --need "modal" --need "tabs" --compact
bunx hmziq-brand show <Name> [Name2 ...] --props
bunx hmziq-brand families --compact
```

- Framework is auto-detected (`--framework svelte|astro|all` overrides); use `--section <name>` or `--full` on `show` for recipes, slots, or examples.
- **One piece per job:** Always compose the component `find` marks `USE`; `show` warns on pieces to avoid.

## 2. Import & Composition Rules

- **Direct subpath imports only:** Import `@hmziqrs/brand-svelte/components/*.svelte`, `@hmziqrs/brand-svelte/ui/*`, or `#brand/components/*.astro` so Tailwind scans only used files.
- **Zero `../` imports:** Use aliases (`#brand/*`, `#src/*`, `#lib/*`, `#root/*`, `@hmziqrs/*`); same-folder `./` only for unavoidable sibling files (e.g., `./$types`).
- **No thin wrappers (`wrapper`):** Never wrap a kit piece just to preset props (add a recipe to `packages/brand-roster/families.json` if working in the kit repo).
- **No copied primitives or grey boxes (`primitive-copy`, `grey-surface`):** Never copy `Chip`, `TabStrip`, or `Rail`; use `Tag` (not vendored `ui/badge`) and `TabStrip driver="panel"` (not `ui/tabs`); never hand-roll `rounded-* bg-muted|secondary p-*` — compose `Card`, `Glass`, or `OutlineCard`.
- Load `references/design-and-layout.md` for visual/token/layout/i18n/comment rules and `references/performance-patterns.md` for bundle/island perf rules.

## 3. Parallel UI Sub-Agents

When authoring multiple independent pages or sections:

- Assign **one sub-agent per page/section** with an explicit owned-file list plus this `SKILL.md` and both `references/*.md` files.
- Keep `site.ts`, layouts, `package.json`, and `project.inlang/settings.json` **coordinator-only**.
- Each sub-agent verifies only its owned files (`bunx hmziq-brand check <files> --no-html --compact`, `bun lint --no-script --type-aware --deny-warnings <files>`, `bun fmt --no-script --check <files>`) and returns files edited, kit pieces used, and needed nav/i18n updates.
- Coordinator runs one fresh build, full `hmziq-brand check`, `doctor`, and `review` after fan-in. Harnesses without sub-agents build sequentially with scoped checks.

## 4. Verify

Run against built HTML so page rules execute (use `--errors-only` or `--max <n>` only while fixing; clear all errors and warnings before finishing):

```sh
bunx hmziq-brand doctor && bunx hmziq-brand lint && bunx hmziq-brand check --compact
```

After any visual edit, run `bunx hmziq-brand review` (with Playwright installed: `bun add -D playwright`) and **open every captured screenshot**.
