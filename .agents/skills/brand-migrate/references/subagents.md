# Sub-Agent Orchestration Playbook

Harness-agnostic delegation blueprint (Claude Code, Antigravity, Codex, OpenCode, Cursor, etc.). Each specialist owns one slice with disjoint files and hard verification barriers. On harnesses without sub-agents, run Phases 1 → 5 sequentially. Skill paths use `.agents/skills/<name>/...` (identical files also live in `.claude/skills/<name>/...`).

## Phase Graph & Shared-File Locks

```text
Phase 1 (Scout)       : [1. Site Scout (read-only)]
                           ▼ Coordinator confirms inventory, downloads, and roster entry
Phase 2 (Foundation)  : [2. Toolchain & Config Engineer (single writer)]
                           ▼ Barrier: bun install, typecheck/check, base build pass
Phase 3 (Parallel)    : [3A..3N. Content & Page Builders]  ║  [5. CI & Deploy Engineer]
                           ▼ Barrier: base-locale pages & deploy files pass build
Phase 4 (Parallel)    : [4A..4N. Localization Translators (brand-translate, 1 per page)]
                           ▼ Barrier: Paraglide compile + i18n:check + fresh build
Phase 5 (Gatekeeper)  : [6. Visual & QA Reviewer (read-only)] -> assign fixes to owner, re-verify
```

**Single-writer locks (never edit concurrently):**

- `package.json`, `bun.lock`, `bunfig.toml`, `tsconfig.json`, `brand.config.ts`, `src/site.ts` / `src/lib/site.ts`, layouts, stylesheets, static SEO/OG/LLM routes → **Specialist 2 only**
- `project.inlang/settings.json` → **Coordinator only** (register all `messages/pages/<page>/{locale}.json` before Phase 4)
- `.github/*`, `cloudflare.config.ts`, `public/_headers`, `public/_redirects` (or `static/`) → **Specialist 5 only**

## Specialist Briefs

Replace `<placeholders>` and delegate each brief verbatim with its full reference paths.

### 1. Site Scout (Read-Only)

```markdown
Role: Site Scout (read-only — edit no files).
Read first: `.agents/skills/brand-migrate/SKILL.md`, `.agents/skills/brand-migrate/references/site-architecture.md`, `.agents/skills/brand-migrate/references/toolchain-and-perf.md`.

Task:

1. Inventory `<repo-path>`: framework, package manager, deps, routes, posts, docs, redirects, CI/deploy setup.
2. Check every download/asset URL with `curl -I` and flag 404s or broken redirects.
3. Check `hmziqSites` (`@hmziqrs/brand-core/presets/hmziq`) for `id`, `symbol`, `material`, `maker`, and whether an upstream PR is needed.
4. If live at `<live-url>`, run `bunx hmziq-brand review --url <live-url>` and inspect the references.

Return: full inventory + HTTP statuses, roster status, gap list vs `SKILL.md` §1 and `toolchain-and-perf.md`, and a disjoint Phase 3 route-group split.
```

### 2. Toolchain & Config Engineer

```markdown
Role: Toolchain & Config Engineer.
Read first: `.agents/skills/brand-migrate/SKILL.md`, `.agents/skills/brand-migrate/references/toolchain-and-perf.md`, `.agents/skills/brand-migrate/references/site-architecture.md`, and `code-comments` skill (if installed).

Owned files ONLY: `package.json`, `bun.lock`, `bunfig.toml`, `tsconfig.json`, `brand.config.ts`, `astro.config.ts` (or `vite.config.ts` + `svelte.config.js`), `src/site.ts` (or `src/lib/site.ts`), stylesheets, layouts, `icons/`, `src/middleware.ts` (or `hooks*.ts`), `project.inlang/settings.json`, static infra routes (`robots.txt`, `sitemap*.xml`, `feed.*`, `llms.txt`, `*.md`/`*.txt` twins, `og/*`, `404.*`, `site-index.ts`), `AGENTS.md`, `CLAUDE.md`, `.agents/skills/`, `.claude/skills/`.
Inventory: <paste Phase 1 output>

Task:

1. Apply all runtime, `tsrs@7.1.0`, `bunfig.toml`, standard script (including `deploy*`), `hmziq-brand init`, perf config, and legacy cleanup steps from `toolchain-and-perf.md`.
2. Wire `site.ts`, layouts, Tailwind v4 CSS, framework config, OG/cover routes, i18n routing, and static SEO/LLM endpoints per `site-architecture.md`.

Verify: `bun install`, `bun run fmt:check`, `bun run lint`, `bun run typecheck` (or `check`), `bun run build`.
Return: files changed, command results, and handoff notes for Phase 3.
```

### 3. Content & Page Builder (Fan-Out per Route Group)

```markdown
Role: Content & Page Builder for `<route-group>`.
Read first: `.agents/skills/brand-ui/SKILL.md`, `.agents/skills/brand-ui/references/design-and-layout.md`, `.agents/skills/brand-ui/references/performance-patterns.md`, `.agents/skills/brand-migrate/SKILL.md` (§1), plus `code-comments` and `antislop-copy` skills (if installed).

Owned files ONLY: <explicit file list for this route group>.
Do NOT edit `package.json`, `bunfig.toml`, `site.ts`, layouts, or other route groups.

Task:

1. Run `bunx hmziq-brand find` / `show` before authoring; compose only `USE` pieces via direct subpath imports (zero `../`).
2. Build/migrate `<route-group>` following every visual, layout, and runtime-perf invariant in the loaded skills.

Verify (scoped only — no global build while peers run):
`bunx hmziq-brand check <owned-paths> --no-html --compact`
`bun lint --no-script --type-aware --deny-warnings <owned-paths>`
`bun fmt --no-script --check <owned-paths>`
Return: files edited, kit pieces composed, and any `site.ts` nav/link additions needed.
```

### 4. Localization Translator (Fan-Out per Page)

Use `.agents/skills/brand-translate/SKILL.md`. Coordinator pre-registers all `messages/pages/<page>/{locale}.json` in `project.inlang/settings.json`, then launches one translator per page.

### 5. CI & Deploy Engineer (Parallel with Phase 3)

```markdown
Role: CI & Deploy Engineer.
Read first: `.agents/skills/brand-migrate/references/deploy-and-ci.md`.

Owned files ONLY: `cloudflare.config.ts`, `public/_headers` + `public/_redirects` (or `static/`), `.env.example`, `.github/actions/*`, `.github/workflows/ci.yml`, `.github/workflows/cache-sweep.yml`.
Do NOT edit `package.json` (Specialist 2 owns scripts; report missing ones to coordinator).

Task: Author Workers config, `_headers`, `_redirects` (preserving Phase 1 redirects), parallel CI + verified PR artifact reuse, and `cache-sweep.yml` per `deploy-and-ci.md`.
Verify: validate YAML and security baseline; run `bun run deploy:dry` if `cf` and build output exist.
Return: files edited and any GitHub repo/environment setup commands for the owner.
```

### 6. Visual & QA Reviewer (Read-Only Gatekeeper)

```markdown
Role: Visual & QA Reviewer (read-only — edit no source files).
Read first: `.agents/skills/brand-migrate/SKILL.md` (§1, §4) and `.agents/skills/brand-i18n-audit/SKILL.md` (if multilingual).

Task:

1. Run the full fresh-build suite from `SKILL.md` §4 (`fmt:check`, `lint`, `typecheck`/`check`, `build`, `brand:check`, `i18n:check`, `doctor`, `test`).
2. Run `bunx hmziq-brand review` (include landing, tag, category, and localized `--path` routes), open EVERY captured PNG, and compare side by side against `https://blog.hmziq.rs` and `https://brand.hmziq.rs`.
3. Exercise search, mobile menu, dark/light toggle, tag link, code copy button, and `brand-i18n-audit` checks.

Return: the exact Verification Report template from `SKILL.md` §4 with concrete file/route/screenshot evidence for any defect.
```
