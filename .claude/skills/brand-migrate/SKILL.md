---
name: brand-migrate
description: Build a new site on, migrate an existing Astro or SvelteKit site to, or upgrade and modernize an existing site on the @hmziqrs/brand-* design system. Use whenever starting a brand website, moving an existing site onto the hmziq family look, upgrading brand packages or legacy toolchains (Bun 1.5, tsrs 7.1, bunfig.toml lint/fmt, brand-textures, brandLucide, Pagefind/Firebase CSP, parallel GitHub Actions CI, Cloudflare Workers static deploys), or running end-to-end screenshot QA against the family reference sites — even if the user only says "put this site on brand", "upgrade brand", "match the family", or "fix the site setup".
---

# Put a Site on `@hmziqrs/brand`

A site is done when it matches the family next to `https://blog.hmziq.rs` and (for landing pages) `https://brand.hmziq.rs`, AND ships on the current lean stack (Bun 1.5+, `tsrs@7.1.0`, native `bun lint`/`bun fmt`/`bun check`, lazy runtime, parallel CI, Cloudflare Workers). Passing automated checks alone never proves visual family match — open side-by-side screenshots before finishing.

## Mode Selection & Reference Routing

Pick your mode, then load only the reference for the slice you own:

- **New site:** Scaffold with `bun run new-project <astro|svelte> <folder>` (from `hmziqrs/brand`), or install matched `@hmziqrs/brand-*` packages and run `bunx hmziq-brand init`.
- **Migrate existing site:** Inventory every route, doc, post, redirect, and download (`curl -I` each download link to catch dead URLs) before changing code.
- **Upgrade / modernize existing brand site:** Start with `references/upgrade.md`, then apply any missing items from `references/toolchain-and-perf.md`, `references/site-architecture.md`, and `references/deploy-and-ci.md`.

| Slice                                                                          | Read                               |
| ------------------------------------------------------------------------------ | ---------------------------------- |
| Multi-agent delegation, disjoint file locks, specialist briefs                 | `references/subagents.md`          |
| Bun 1.5, `tsrs@7.1.0`, `bunfig.toml`, perf, lazy islands, legacy cleanup, TLA+ | `references/toolchain-and-perf.md` |
| `site.ts`, family roster, framework configs, pages, OG/covers, i18n, SEO       | `references/site-architecture.md`  |
| Cloudflare Workers `cf`, `_headers`, `_redirects`, parallel CI, security       | `references/deploy-and-ci.md`      |
| `hmziq-brand upgrade`, modernization index, local tarball testing              | `references/upgrade.md`            |
| Component discovery (`find`/`show`), tokens, layout, author-level perf         | `brand-ui` skill                   |
| Parallel per-page localization (`project.inlang` + Paraglide)                  | `brand-translate` skill            |
| Visual & structural RTL / SEO audit on built localized routes                  | `brand-i18n-audit` skill           |

## 1. Non-Negotiable Visual & Structural Rules

Every item below was shipped once and rejected by the owner. Never keep a rejected look as an option:

| Rejected                                                                | Required instead                                                                                                        | Caught by                             |
| ----------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- | ------------------------------------- |
| Different or non-sticky header; custom footer                           | Sticky kit `NavBar` + `<SiteFooter />` (`hmziq` preset, `footer.command`, changelog version) on every page incl. 404    | `site-chrome`, `sticky-nav`           |
| Initiative icon without material, or personal project with one          | Initiatives use their assigned material; personal projects stay plain (see `references/site-architecture.md` §1)        | `flat-mark`, `doctor`                 |
| Gray filled cards or gray bands                                         | `Card` on page background; dark `--card` equals `--background`                                                          | `gray-band`, `grey-surface`, `doctor` |
| Plain post rows on any page (including tags/categories)                 | `PostList` `variant="pictures"` or `"cards"`                                                                            | `post-rows`                           |
| Heading left + body right; lede under section headings                  | Top-to-bottom order (`layout="stack"` or `"center"`); visible ledes only on articles and error pages                    | `split-heading`, `section-lede`       |
| Materials as wallpaper, tints, washes, glows, or >2 materials/3 tiles   | Material only in icon, hero `stage`, or behind a real object (`SurfaceTile`) with captions on `Glass` or solid plate    | `material-use`                        |
| Frosted `Glass` on plain page, over gradients, nested, or around window | `Glass` only over material/photo or chrome overlays; use `shadow-overlay` around opaque windows                         | `glass-ground`                        |
| Wrapping or copying a kit primitive                                     | Compose the single `USE` piece from `hmziq-brand find`                                                                  | `primitive-copy`, `wrapper`           |
| Fake hero output or single-theme app screenshot                         | Real screens rendered in HTML from repo data, or real dark/light captures via `<ThemedImage>`                           | Screenshots                           |
| Static/shared `og.png`, template favicon, or missing `by <maker>`       | Per-page `ogCardFor` + `renderOgPng`; site's own icon pack in `icons.dir`; leave `maker` to `hmziq` preset              | `shared-og`, `doctor`                 |
| Landing without `HeroShell` + orange close, or empty/CSP-broken search  | `HeroShell` first in `<main>` (behind frosted nav), `<Section band="orange">` close; Pagefind CSP + tested search query | `empty-search`, screenshots           |

Design like `https://brand.hmziq.rs` (copy how the system works, not its exact sections): mostly plain black ground with thin outlined tiles, varied tile types (window, metric, Q&A, command) instead of repeated identical card grids, one orange tile, and one orange closing band.

## 2. Sub-Agent Pipeline

Split work across **6 disjoint specialist roles** (full phase graph, file locks, and ready-to-paste briefs in `references/subagents.md`):

1. **Site Scout** (read-only) — route/asset/download inventory, roster status, reference screenshots, gap audit.
2. **Toolchain & Config Engineer** (single writer) — `package.json`, `bunfig.toml`, `tsrs`, `site.ts`, layouts, stylesheets, static SEO/OG/LLM routes. _Barrier: install + typecheck + base build pass._
3. **Content & Page Builders** (parallel per route group) + **CI & Deploy Engineer** (parallel: `.github/`, `cloudflare.config.ts`, `_headers`, `_redirects`). _Barrier: base build passes._
4. **Localization Translators** (parallel per page via `brand-translate`, if multilingual). _Barrier: compile + `i18n:check` + fresh build._
5. **Visual & QA Reviewer** (read-only) — full checks, `hmziq-brand review`, opened side-by-side screenshots, `brand-i18n-audit`.

**Coordinator rules:** Never let concurrent sub-agents edit shared config files. For several sites at once, finish and get screenshot approval on one site first before migrating the rest. Always pass this `SKILL.md` plus the role's exact reference file — never a shortened checklist. Harnesses without sub-agents run Phases 1 → 5 sequentially.

## 3. Before Writing Code

1. Install matched `@hmziqrs/brand-*` versions (include `@hmziqrs/brand-textures` whenever textured marks or static shader posters render).
2. If an existing site is live, run `bunx hmziq-brand review --url <live-url>` and open the reference images first.
3. Verify every existing route, redirect, and download URL (`curl -I`).
4. If an hmziq family site is missing from `hmziqSites` (`packages/brand-core/src/presets/hmziq.ts` upstream), add it there first so sibling footers link to it.

## 4. Mandatory Proof & Report

Run every applicable check on a fresh build (`check` instead of `typecheck` on SvelteKit; `i18n:check` if `project.inlang` exists; `test` if tests exist) and fix all warnings:

```sh
bun run fmt:check && bun run lint && bun run typecheck && bun run build && bun run brand:check && bun run i18n:check && bun run doctor && bun run test
```

Install Playwright (`bun add -D playwright && bunx playwright install chromium`) and run `bunx hmziq-brand review` (adding landing, tag, category, and localized routes via `--path`):

1. **Open every screenshot** and compare side by side against `https://blog.hmziq.rs` and `https://brand.hmziq.rs`.
2. Fix every visual discrepancy not explained by the site's content, rebuild, and re-capture until clean.
3. Test interactively in a browser: search a docs word, mobile menu, dark/light toggle, tag link, code copy button, and `brand-i18n-audit` for localized routes.

End with this report (never claim "matches the family" without inspecting opened screenshots):

```markdown
## Verification Report

- **Checks:** pass/fail per command (`fmt:check`, `lint`, `typecheck`, `build`, `brand:check`, `i18n:check`, `doctor`, `test`)
- **Review images:** `<path-to-output-dir>`
- **Per-page comparison:** `/` | `/docs/...` | `/blog/...` | `/changelog/` & `/404` | localized routes — `<header, footer, hero/materials, tiles, mobile>`
- **Interactive checks:** search, mobile menu, theme toggle, tag link, copy button
- **Remaining differences / unchecked items:** `<list or "None">`
```

When the owner corrects something, fix it across every page and sibling site, then fix the root cause: kit first, `brand-check` rule second, skill last.
