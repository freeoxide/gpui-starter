---
name: brand-i18n-audit
description: Visually and structurally audit localized routes (/ar/, /zh/, /) for RTL direction, logo/mark LTR locks, Rings mirroring, arrows, untranslated chrome, and SEO tags.
---

# Brand i18n Audit

Run this skill after translating pages, changing layout/nav/footer/logo components, or editing locale routing.

## Structural checks

- **Real locale URLs only:** base locale at `/`, others at `/ar/...`, `/zh/...`. Never `localStorage`, cookies, or `?lang=` (`scripts/lint-brand.ts` `locale runtime`).
- **Trailing slashes:** `site.trailingSlash` in `site.ts` matches `astro.config.ts` / SvelteKit config and is passed to `localizedSitemap(...)` and `localizedPath(...)`.
- **SEO head tags:** every localized page renders `<LocalizedHead>` with `hreflang` alternates (`en`, `ar`, `zh`, `x-default`) and one canonical URL.
- **No parent-relative imports** in `[locale]` routes (`#src/*`, `#lib/*`, `#root/*`).

## RTL & visual rules (every component)

- **Brand logos stay LTR:** `dir="ltr"` on `wordmark`, `mark`, `fit-wordmark`, `nav-bar` brand link, `footer-brand`, `footer-family` links, `docs-header` brand link, and `footer-bottom` copyright line.
- **Half-circle `<Rings>` mirror in RTL:** `rtl:-scale-x-100` on `<svg data-slot="rings">` so the flat cut stays flush against the viewport edge.
- **Directional arrows flip in RTL:** Lucide `ArrowRight`/`ChevronRight` flip automatically via `system.css`; raw Unicode `→` / `←` need `rtl:-scale-x-100`.
- **Physical CSS classes:** never use `left-`, `right-`, `ml-`, `mr-`, `pl-`, `pr-`, `text-left`, `text-right` where logical `start-`, `end-`, `ms-`, `me-`, `ps-`, `pe-`, `text-start`, `text-end` belong.
- **Untranslated islands:** any hardcoded English mockup or code block inside an RTL page must carry `lang="en" dir="ltr"` (or `dir="ltr"` for code/CLI).

## Visual verification (mandatory before claiming done)

1. Build the site (`bun run --cwd apps/site build`).
2. Serve `dist/` locally and take headless Playwright screenshots at `1440×900` for:
   - `/` (English hero)
   - `/ar/` (hero initial, hero scrolled to show `<Rings>`, and footer)
   - `/zh/` (hero)
   - Every newly translated page in `/ar/` (e.g. `/ar/recipe/`, `/ar/rules/`, `/ar/stack/`, `/ar/media/`, `/ar/promos/`)
3. Open every screenshot and check for clipped/unmirrored `<Rings>`, flipped logos/marks/copyright, unflipped arrows, flipped English punctuation (`.Text`), or untranslated nav/footer chrome.
