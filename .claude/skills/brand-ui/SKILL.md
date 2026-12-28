---
name: brand-ui
description: Discover, compose, and verify @hmziqrs/brand-* UI components with the hmziq-brand CLI before writing or editing Astro or Svelte UI.
---

# Brand UI

## 1. Discover and Compose First

- Run `bunx hmziq-brand find "<need>" --compact` (or repeatable `--need "<q>"`, `--limit <n>`, `--with-props`) before writing any component or UI markup. Framework is auto-detected from `AGENTS.md`, config files, or `package.json` (`--framework svelte|astro|all` overrides). Use `bunx hmziq-brand families --compact` if nothing matches.
- Run `bunx hmziq-brand show <Name> [Name2 ...] --props` (or `--compact`, `--section <name>`, `--full`) for props, sub-parts, slots, drivers, variants, types, and demo examples instead of opening component source files.
- Import components directly by subpath (`@hmziqrs/brand-svelte/components/*.svelte`, `@hmziqrs/brand-svelte/ui/*`, `#brand/components/*.astro`). Do not read kit barrels or `pieces.json`.
- Import built-in company/chain logos from `@hmziqrs/brand-core/brand-icons` (41 glyphs) for `<BrandIcon>`; install `simple-icons` in the app only when a logo is not included.
- Never wrap a kit component only to preset props (`wrapper`); compose it directly or add a recipe to `families.json`.
- Never copy kit primitives (`Chip`, `TabStrip`, `Rail`) or import vendored `ui/badge` (use `Tag`) or `ui/tabs` (use `TabStrip driver="panel"`) (`primitive-copy`).
- Never hand-roll padded rounded neutral boxes (`rounded-* bg-muted|secondary p-*`); compose `Card`, `Glass`, or `OutlineCard` (`grey-surface`).

## 2. Tokens, Radii, and Motion

- **Colors (`colors`):** Theme tokens only (`bg-muted`, `text-foreground`, `var(--primary)`). No hex, rgb, oklch, named CSS colors, `*-black`/`*-white`, or Tailwind numbered palettes (`slate-500`).
- **Scale (`scale`, `scale-names`):** Spacing steps `0 1 2 3 4 6 8 12 16 24 32` only (no `*-0.5`, arbitrary `px`/`rem`, or `p-px`). Weights `font-normal`/`medium`/`semibold`; fonts `font-sans`/`heading`/`mono`; radii and shadows by role (`rounded-button`, `-control`, `-card`, `-overlay`, `-chip`, `-pill`; `shadow-none`/`raised`/`overlay`), never `rounded-sm`..`4xl` or `shadow-sm`..`2xl`.
- **Concentric radii (`radius-nesting`):** `rounded-control` + `p-1` → `rounded-control-inner`; `rounded-card`/`overlay` + `p-1` → `rounded-overlay-inner`; `p-2` → `rounded-card-inner`; `rounded-control` + `p-2` → `rounded-none`.
- **Controls (`controls`) and labels (`labels`):** No `rounded-pill` on controls (except `role="switch"`). No `uppercase` with `font-mono` or positive `tracking-*` (use `type.label` / `type.small`).
- **Motion (`motion`):** Feedback is color-only. No translate, scale, rotate, or border/padding/font-weight changes on hover, focus, active, or state; no `zoom-*`; `slide-*` only in `sheet`/`drawer`.
- **Lean runtime:** Shader textures live in `@hmziqrs/brand-textures`, which every site with a footer or favicon mark needs. Ingot `Mark` tiles render flat at `<= 20px` (`INGOT_FLAT_MAX = 20`) and textured above `20px` (e.g. `24px` in `FooterFamily`); `SiteFooter` `family` accepts `boolean | FooterFamilyProps`. `CodeBlock` and `CodeLines` highlight synchronously on SSR and lazy-load Shiki and each language grammar on demand in the browser.

## 3. Page Structure, i18n, and Hygiene

- **Page opening (`above-h1`):** Nothing above `<h1>` inside `<main>` (no eyebrows, kickers, or badges).
- **One choice per job (hard rule):** Use the piece `find` marks as the one to use. A variant existing in the kit is not a reason to use it.
- **Hero and closing band:** `HeroShell` opens a landing page and `<Section band="orange">` closes it. `find` and `show` warn about the pieces not to use.
- **Screens of an app:** draw them in HTML from the repository's own data (theme files, locale strings) when it has any. Otherwise use a real capture in dark and light with `<ThemedImage image={{ src: light, alt }} dark={dark} />`. Never one screenshot per theme, and never invented output.
- **Reading order (hard rule):** People read top to bottom. Never put a heading on the left and its text on the right, in kit or hand-written markup (`split-heading`).
- **Section headings (hard rule):** Never use horizontal/split section heading layouts (`layout="split"` is removed from `Section` and `SectionHead`; default is `"stack"`, only `"stack" | "center"` allowed). Omit section `lede` descriptions after headings — let the heading and content speak directly.
- **Blog lists (hard rule):** Never list posts as plain vertical rows, on any page. Use `variant="pictures"` or `variant="cards"`, also for tags, categories and archives (`post-rows`).
- **Materials (hard rule):** A material belongs to an initiative (freeoxide projects use `copper-sweep`). Personal projects have plain icons. Use it in the icon, the hero, or behind a real object such as an app window (`SurfaceTile`), with text on frosted glass or a solid plate (`material-use`). At most two materials and three such surfaces per page besides the hero; most tiles stay plain. No tints, washes or glows. Reference: `https://brand.hmziq.rs`.
- **Frosted glass:** use `Glass` for captions, commands and panels over a material or picture, and for overlays and the header. Never around an opaque window, on the plain page, on other glass, or over a colored gradient (`glass-ground`).
- **Logo hover:** the kit lights up the site name in the header and footer. Do not add another logo effect, and do not enlarge the footer name: 88px is the limit.
- **Header and footer (hard rule):** Every page uses the kit `NavBar` and `SiteFooter` filled from `site.ts` (`site-chrome`, `sticky-nav`). Do not build a second one for docs.
- **Dark card surface:** Dark-mode `--card` matches `--background` (no gray lifted card fills).
- **Footer and lede (`footer-form`, `duplicate-lede`):** No `<form>` in `SiteFooter`. Keep utility page descriptions in `<head>` meta only; do not duplicate `<meta name="description">` in `page-intro-lede`.
- **i18n (`literal-text`, `rtl`, `intl`, `messages`, `locale-links`):** Look up existing keys with `bunx hmziq-brand i18n find "<text>"` before adding strings. Use logical CSS (`ms-`, `ps-`, `start-`, `text-start`), pass explicit locales to `Intl`/`.toLocale*`, import individual Paraglide message modules (no barrel/`m`), and use locale link helpers.
- **Locale URLs (hard rule):** Use real locale URL prefixes (`/ar/...`, `/zh/...`, base locale at `/`). Never store or switch locale via `localStorage`, cookies, or `?lang=` query params. Wire `createI18nMiddleware`, `[locale]` routes, default `LocaleSwitcher` URLs (do not override `hrefFor` to `?lang=` or `#` outside isolated component demos), `localizedSitemap`, and `siteChrome` with `brandkit_pages_nav_*` so nav, footer, and CTA labels translate per locale. `firebase-analytics.ts` tracks locale automatically via `page_path`, `locale_change` (`from_locale` -> `to_locale`), and `search.locale`.
- **Comments and suppressions (`comments`, `suppressions`):** Zero code comments except single-line `// why: ...`, `/* why: ... */`, `/** @deprecated ... */` on exports, `/** @type { ... } */` in JS, `/// <reference ... />`, and bin shebangs; zero `*-ignore`, `*-disable`, or `data-brand-allow`.

## 4. Verify

- Run `bunx hmziq-brand review` after any visual change and open the images. It works best with Playwright (`bun add -D playwright`). Rendering without errors is not the same as looking right.
- Run `bunx hmziq-brand doctor`, `bunx hmziq-brand lint`, and `bunx hmziq-brand check --compact` (with built HTML so the page rules run). Use `--errors-only` or `--max <n>` to trim output.
