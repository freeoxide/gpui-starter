---
name: brand-translate
description: Translate Astro or SvelteKit @hmziqrs/brand-* site pages into all configured locales (such as en, ar, zh, or any BCP-47 tag) using collision-free Inlang/Paraglide message packs and parallel sub-agents. Use whenever localizing pages, adding a new language to a brand site, replacing hardcoded page copy with Paraglide messages, wiring @hmziqrs/brand-core/dist/inlang-plugin.js, or splitting translation work across sub-agents.
---

# Brand Translate

Localize Astro and SvelteKit pages across all configured locales (`en`, `ar`, `zh`, or any BCP-47 tag) with zero merge conflicts and zero duplicated brand keys.

## 1. Message Architecture & Routing

1. **Inlang plugin (`project.inlang/settings.json`):** Use `./node_modules/@hmziqrs/brand-core/dist/inlang-plugin.js` (bundles `@inlang/plugin-message-format` and auto-inherits regional tags like `ar-SA`/`zh-CN`). Order `pathPattern` strictly (brand packs first, brand overrides second, project/page packs last — last file wins):
   ```json
   {
     "modules": ["./node_modules/@hmziqrs/brand-core/dist/inlang-plugin.js"],
     "plugin.inlang.messageFormat": {
       "pathPattern": [
         "./node_modules/@hmziqrs/brand-core/messages/common/{locale}.json",
         "./node_modules/@hmziqrs/brand-core/messages/kit/{locale}.json",
         "./node_modules/@hmziqrs/brand-core/messages/pages/{locale}.json",
         "./messages/brand/{locale}.json",
         "./messages/pages/<page>/{locale}.json"
       ]
     }
   }
   ```
2. **Collision-free per-page packs:** Store page copy in `messages/pages/<page>/{locale}.json` (`"$schema": "https://inlang.com/schema/inlang-message-format"`) with `site_<page>_*` keys.
3. **Reuse brand keys first:** Query `bunx hmziq-brand i18n find "<text>"` before adding keys; reuse `brandkit_*` keys and standard page builders (`standardLegalDocs`, `standardContactPage`, `standardNotFoundPage`, `standardFaqIntro`). Import individual `$paraglide/messages/<key>.js` modules only (never barrels/`m`).
4. **Locale-aware URLs, twins, & search:**
   - Real prefixes only (`/ar/...`, `/zh/...`, base locale at `/`; never `localStorage`, cookies, or `?lang=`) from one `[locale]` route tree (zero `../`).
   - Pass `baseLocale` to `llmsSectionsFromIndex`, `twinEntries`, and `pageMarkdown`/`pageText`.
   - Pass `locales` and `mdTwin` to `localizedSitemap` (`@hmziqrs/brand-core/i18n/routing`) for `sitemap-0.xml` alternates, and `twins={{ md, txt }}` to `SiteHead` for HTML `<link rel="alternate" type="text/markdown">`.
   - In docs layouts, include `<span class="sr-only" data-pagefind-ignore data-pagefind-meta="group">` and `data-pagefind-meta="locale" data-pagefind-filter="locale:${locale}"`.

## 2. Translation & Bidi Rules

- Keep brand/product names, URLs, hex/CSS tokens, CLI commands, and code literals untranslated.
- Isolate LTR fragments inside RTL pages with `dir="ltr"` (standalone code/CLI/URLs/lockups) or `<bdi dir="ltr">` (inline versions/metrics).
- Remove temporary `lang="en" dir="ltr"` wrappers as soon as a page is wired to Paraglide (keep only on genuinely English-only legal/reference bodies).
- Use logical CSS utilities (`ms-`/`me-`/`ps-`/`pe-`/`start-`/`end-`/`text-start`/`text-end`) and pass explicit locales to `Intl.*`/`.toLocale*`.

## 3. Parallel Sub-Agent Fan-Out

1. **Coordinator pre-step (single writer):** Confirm `locales`/`baseLocale` and pre-register all `./messages/pages/<page>/{locale}.json` patterns in `project.inlang/settings.json` before spawning translators.
2. **Spawn one translator per page** (run sequentially on harnesses without sub-agents; skill also lives at `.claude/skills/brand-translate/SKILL.md`):
   ```markdown
   Role: Localization Translator for `<page>`.
   Read first: `.agents/skills/brand-translate/SKILL.md` (and `code-comments` if installed).
   Target locales: `<locales>`.
   Owned files ONLY: `messages/pages/<page>/{locale}.json` (all target locales) and `<page file(s)>`.
   Do NOT edit `project.inlang/settings.json`, `site.ts`, layouts, or other pages; do NOT run global build/compile.

   Task: Apply §1–§2 — reuse `brandkit_*` keys via `hmziq-brand i18n find`, extract `site_<page>_*` keys across all locales, wire individual `$paraglide/messages/<key>.js` imports, apply bidi/logical CSS, remove temporary `lang="en"` wrappers, and validate JSON.
   Return: files edited, key count per locale, reused `brandkit_*` keys, and shared nav/chrome strings for the coordinator.
   ```
3. **Coordinator barrier after fan-in:** Run checks (`check` instead of `typecheck` on SvelteKit; or `bunx hmziq-brand i18n --project project.inlang --outdir <paraglide-dir> --strict` if `i18n:check` is absent), then hand the built output to `brand-i18n-audit`:
   ```sh
   bun run i18n:check && bun run fmt:check && bun run lint && bun run typecheck && bun run build && bun run brand:check
   ```
