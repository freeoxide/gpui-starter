---
name: brand-i18n-audit
description: Visually and structurally audit localized routes (/, /ar/, /zh/, or any configured BCP-47 locale) in an Astro or SvelteKit @hmziqrs/brand-* site for RTL direction, logo/mark LTR locks, Rings mirroring, directional arrows, untranslated chrome, and hreflang/canonical/markdown-twin SEO tags. Use after translating pages, adding a locale, editing layout/nav/footer/logo/RTL CSS, or whenever verifying multilingual or Arabic/RTL pages.
---

# Brand i18n Audit

Verify both HTML/SEO structure and real rendered screenshots across every locale in `project.inlang/settings.json`. Automated i18n checks alone never catch clipped RTL graphics, flipped brand marks, or untranslated nav chrome.

## 1. Automated & Structural Checks

1. Read `baseLocale` and `locales` from `project.inlang/settings.json` and confirm the build dir (`dist/` for Astro, `build/` for SvelteKit).
2. Run strict automated gates:
   ```sh
   bunx --bun hmziq-brand i18n --project project.inlang --outdir <paraglide-dir> --strict
   bunx --bun hmziq-brand check --compact
   bunx --bun hmziq-brand doctor
   ```
3. Verify built HTML and routing invariants:
   - **Real locale prefixes only:** Base locale at `/`, others at `/<locale>/...`; zero `localStorage`, cookie, or `?lang=` locale switching in `src/`.
   - **Root attributes & slashes:** Matching `<html lang="<locale>" dir="ltr|rtl">`, matching `trailingSlash` across config/`localizedSitemap`/`localizedPath` (`link-slash` clean), and zero `../` imports in `[locale]` routes.
   - **SEO head & twins:** `<LocalizedHead>` emits `hreflang` alternates for all available locales + `x-default`, one self-referencing canonical (omitted on `noindex: true` pages without explicit canonical), normalized `og:locale` + `og:locale:alternate`, and `<link rel="alternate" type="text/markdown">` on pages with `.md` twins (including localized roots when supported). On SvelteKit, confirm no duplicate canonicals or favicons (`canonical={head === undefined}` on `LocalizedHead`, no hardcoded `<link rel="icon">` in `src/app.html`).

## 2. RTL & Visual Checklist

Check every RTL (`ar`, `ar-*`, `he`, `fa`, `ur`) and CJK/non-base locale:

- **Brand logos & copyright stay LTR:** `dir="ltr"` on `wordmark`, `mark`, `fit-wordmark`, `nav-bar` brand link, `footer-brand`, `footer-family` links, `docs-header` brand link, and `footer-bottom` copyright.
- **Mirrored graphics & arrows:** `<svg data-slot="rings">` has `rtl:-scale-x-100` (flat cut stays flush to viewport edge). Lucide `ArrowRight`/`ChevronRight` flip via `system.css`; raw `→`/`←` carry `rtl:-scale-x-100`.
- **Logical CSS & bidi isolation:** Zero physical `left-`/`right-`/`ml-`/`mr-`/`pl-`/`pr-`/`text-left`/`text-right` where logical utilities belong. Hardcoded English mockups carry `lang="en" dir="ltr"`; code/CLI/metrics carry `dir="ltr"` or `<bdi dir="ltr">` so punctuation never flips to `.Text`.
- **Translated chrome:** Nav, CTAs, footer headings, breadcrumbs, search triggers, theme/locale switchers, and 404 render in the active locale with zero stray English.

## 3. Parallel Per-Locale Visual Audit

Coordinator builds once (`bun run build`), then spawns one read-only auditor per non-base locale (or runs sequentially on single-agent harnesses; skill also lives at `.claude/skills/brand-i18n-audit/SKILL.md`):

```markdown
Role: Locale Visual & Structural Auditor for `<locale>` (read-only — edit no files).
Read first: `.agents/skills/brand-i18n-audit/SKILL.md`.
Build dir: `<dist-or-build-dir>`. Routes: `/<locale>/` + all new/changed routes under `/<locale>/...` (compare against `/`).

Task:

1. Check built HTML against §1 (lang/dir, canonical, hreflang + x-default, og:locale, markdown alternates).
2. Serve locally on ephemeral port `0` or run `bunx hmziq-brand review --path /<locale>/ ...` with a unique `--out` dir (avoiding collisions across parallel auditors); capture Playwright screenshots at `1440x900` and `390x844` (dark & light): hero, scrolled mid-page, footer.
3. Open EVERY PNG and audit against §2. Never skip opening screenshots.
4. Return the §4 Audit Report.
```

## 4. Audit Report Format

```markdown
## i18n Audit Report — `<locale>`

- **Automated gates:** `i18n --strict`, `brand check`, `doctor` (pass/fail)
- **HTML/SEO tags:** `<html lang/dir>`, canonical, `hreflang` + `x-default`, `og:locale`, `text/markdown` alternates
- **Screenshots opened:** `<folder or file list>`
- **Per-route visual findings (1440px & 390px, dark & light):** `/<locale>/` | `/<locale>/<route>/` — `<header, hero/Rings, arrows, bidi, footer, mobile>`
- **Defects to fix:** `<file/route + exact issue, or "None">`
```
