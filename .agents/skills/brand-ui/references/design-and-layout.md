# Design, Layout, i18n, and Hygiene Rules

Canonical UI rules enforced by `@hmziqrs/brand-check` and owner review.

## 1. Tokens, Closed Scales, and Zero Motion

- **Colors (`colors`):** Theme tokens only (`bg-muted`, `text-foreground`, `var(--primary)`). Zero hex, `rgb()`, `oklch()`, named CSS colors, `*-black`/`*-white`, or Tailwind numbered palettes outside theme files. Dark `--card` must equal `--background`.
- **Closed scales (`scale`, `scale-names`):**
  - Spacing: `0 1 2 3 4 6 8 12 16 24 32` only (no `*-0.5`, arbitrary `px`/`rem`, or `p-px`).
  - Weights: `font-normal`, `font-medium`, `font-semibold`; families: `font-sans`, `font-heading`, `font-mono`.
  - Role radii: `rounded-button`, `rounded-control`, `rounded-card`, `rounded-overlay`, `rounded-chip`, `rounded-pill` (never `rounded-sm`..`4xl`).
  - Role shadows: `shadow-none`, `shadow-raised`, `shadow-overlay` (never `shadow-sm`..`2xl`).
- **Concentric inner radii (`radius-nesting`):** `rounded-control` + `p-1` → `rounded-control-inner`; `rounded-card`/`rounded-overlay` + `p-1` → `rounded-overlay-inner`; `+ p-2` → `rounded-card-inner`; `rounded-control` + `p-2` → `rounded-none`.
- **Controls & labels (`controls`, `labels`):** `rounded-pill` on controls only for `role="switch"`. Never pair `uppercase` with `font-mono` or positive `tracking-*` (use `type.label` / `type.small` from `@hmziqrs/brand-core/recipes`).
- **Zero motion (`motion`):** Color-only hover/focus/active feedback — zero translate, scale, rotate, border-width, padding, or font-weight shifts. No `zoom-*`; `slide-*` only inside `sheet` or `drawer`.

## 2. Page Structure, Materials, and Social Images

- **Opening & reading order (`above-h1`, `split-heading`, `section-lede`, `duplicate-lede`):** Nothing above `<h1>` inside `<main>`. Top-to-bottom order only (`layout="stack"` or `"center"`). Omit `lede` under section headings and on utility/legal pages; keep visible ledes only on editorial articles and error pages. On docs and utility pages a lede must not repeat `<meta name="description">` (`duplicate-lede`); on a post, `PostArticle` shows the description as its standfirst.
- **Chrome (`site-chrome`, `sticky-nav`, `footer-form`):** Every page (including docs and 404) renders sticky `NavBar` and `SiteFooter` (`backdrop="heat" | "contour"`, `family`) from `site.ts`. Never put `<form>` inside `SiteFooter`; leave logo hover to the kit and keep footer wordmark `<= 88px`.
- **Landing & blog (`post-rows`):** Open landings with `HeroShell` (first in `<main>` behind frosted nav) and close with `<Section band="orange">` (never `Hero`, `ProductHero`, `BrandHero`). Always use `PostList` `variant="pictures"` or `"cards"` (never `rows`/`list`/`archive`).
- **Materials & glass (`material-use`, `flat-mark`, `glass-ground`):** Initiatives use their assigned material; personal projects keep plain icons. Materials appear only in the icon, hero `stage`, or behind real objects (`SurfaceTile`) — max 2 materials and 3 non-hero surfaces per page, zero tints/washes/glows. Use `Glass` only over material/photo or chrome overlays (never on plain ground, nested, over gradients, or around opaque windows — use `shadow-overlay`).
- **Real screens & `AskAiBar`:** Render real app screens in HTML from repo data when possible, or pair real dark/light captures in `<ThemedImage image={{ src: light, alt }} dark={dark} />`. Use `AskAiBar` (`variant="bar" | "compact" | "sentence"`) or `askAi` on `PostArticle` for static AI prompt links + lazy `Copy Markdown`.
- **OG & covers (`shared-og`):** Draw per-page 1200×630 PNGs via `ogCardFor` + `renderOgPng` / `renderOgPngAsync` (+ Sharp `encodePng` for ~60% smaller opaque PNGs) at `ogPathFor(path)`, and Facebook/X covers via `renderCoverPng` / `renderCoverPngAsync` + `COVER_SIZES` (`@hmziqrs/brand-core/og`). Run `bunx hmziq-brand show renderOgPng` for signatures.

## 3. Localization & Code Hygiene

- **i18n checks (`literal-text`, `rtl`, `intl`, `messages`, `locale-links`):** Query `bunx hmziq-brand i18n find "<text>"` first; use logical CSS (`ms-`/`me-`/`ps-`/`pe-`/`start-`/`end-`/`text-start`/`text-end`); pass explicit locales to `Intl.*`/`.toLocale*`; import individual `$paraglide/messages/<key>.js` modules (never barrels/`m`); route internal links via `localizedPath`.
- **Real locale URLs:** Base locale at `/`, others at `/<locale>/...` (never `localStorage`, cookies, or `?lang=`). Wire `createI18nMiddleware` (Astro) or `createI18nHandle` + `createLocalizedReroute` (SvelteKit), `[locale]` routes, default `LocaleSwitcher`, `localizedSitemap`, and `localizedChrome`.
- **Comments & suppressions (`comments`, `suppressions`):** Zero comments except single-line `why:` notes for external facts, `/** @deprecated ... */`, JS `/** @type { ... } */`, `/// <reference ... />`, and bin shebangs. Zero `@ts-ignore`, `eslint-disable`, `svelte-ignore`, `brand-check-ignore`, or `data-brand-allow`.
