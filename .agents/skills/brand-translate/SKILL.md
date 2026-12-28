---
name: brand-translate
description: Translate Astro or SvelteKit site pages into all configured locales using collision-free Inlang/Paraglide message files and parallel subagents.
---

# Brand Translate

Use this skill when adding or translating marketing/site pages for every configured locale (`en`, `ar`, `zh`, or any added BCP 47 tag).

## Workflow

1. **One message folder per page (zero merge conflicts):**
   - Put page copy in `messages/pages/<page>/{locale}.json` (with `"$schema": "https://inlang.com/schema/inlang-message-format"`).
   - Register each pattern in `project.inlang/settings.json` under `plugin.inlang.messageFormat.pathPattern`.
   - Prefix every key with `site_<page>_*` so keys never collide across pages.
   - Reuse existing `brandkit_*` keys from `@hmziqrs/brand-core/messages/` instead of duplicating them (`brandkit_pages_nav_*`, `brandkit_kit_footer_family`, `brandkit_kit_changelog_latest_release`, etc.).
2. **Fan out in parallel:**
   - Assign one subagent per page (`recipe`, `rules`, `stack`, `media`, `promos`, etc.).
   - Each subagent only edits its own `messages/pages/<page>/{locale}.json` and page file.
   - Subagents must not run global `bun run lint` or `sync-kits.ts` until all parallel agents finish.
3. **What stays untranslated:**
   - Brand names, package/product names, URLs, hex codes, CSS token names, CLI commands, and code literals.
   - Wrap standalone code/CLI snippets and brand lockups in `dir="ltr"`.
4. **Remove temporary English fallbacks:**
   - Only keep `lang="en" dir="ltr"` wrappers on pages whose body content is genuinely untranslated (e.g. English-only docs or legal docs).
   - Remove the wrapper as soon as a page's copy is wired to Paraglide messages.
5. **Verify:**
   - Run `bun run lint` (compiles Paraglide messages, typechecks, runs `lint-brand`).
   - Run the app's `typecheck` and `build`.
   - Run `brand-i18n-audit` visually across every translated locale route.
