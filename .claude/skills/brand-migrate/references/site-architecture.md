# Site Architecture, Pages, SEO, and Localization

Structural specification for Astro and SvelteKit sites on `@hmziqrs/brand-*`.

## 1. Site Config (`src/site.ts` or `src/lib/site.ts`)

Use `defineSite` from `@hmziqrs/brand-core/site`:

- **hmziq family sites:** Set `preset: hmziq` (`@hmziqrs/brand-core/presets/hmziq`) and never set `maker: false` (`doctor` checks it).
  - **Initiatives (textured icon + hero material):** `freeoxide`, `gpui-starter`, `gpui-query`, `gpui-form` (`copper-sweep`); `supernsh`, `supermotion`, `scode` (`brushed-alloy` + 48×48 WebP data-URI logos); `oxlabs` (`carbon-twill`); `rustslop` (`oxide-bloom`, symbol `Rs` in `hmziqSymbolMaterials`).
  - **Personal projects (plain icon, no material):** `hmziq`, `Blog`, `Labs`, `claude-multi`.
- **Required fields:** `id`, `name`, `wordmark`, `url`, `trailingSlash: "always"` (matching framework config), `description`, `basePath` (if subpath-hosted), `lang`, `nav`, `footer`, `socials`, `newsletter`, `feeds`, `og`, `icons: { dir: "./icons" }` (or `true`), `firebase`, `contactEmail`, `sitemap: "/sitemap-index.xml"`.
- **Footer command & live version:** Set `footer.command` in `site.ts`. Derive the version in the layout from root `CHANGELOG.md` via `changelogSummary(markdown)` (`@hmziqrs/brand-core/changelog`) and pass `footer={{ status: { label: latest.v, href: "/changelog/" } }}` to `SiteLayout` and `DocsLayout`.
- **Footer options & copy overrides:** `SiteFooter` supports `backdrop="heat"` (preset default) or `"contour"`, opens non-`mailto:` links in a new tab, and forbids `<form>` inside it (use `<NewsletterBand />` or `/newsletter/`). Override kit strings via `messages/brand/{locale}.json` or component `labels` props.

## 2. Framework Configs, `brand.config.ts`, & Stylesheets

- **Astro (`astro.config.ts`):** Set `site`, `output: "static"`, `trailingSlash: "always"`, `prefetch: { defaultStrategy: "hover" }`, `devToolbar: { enabled: false }`, `integrations: [brand({ site: "./src/site.ts", check: "error", search: true })]`, and font `assetsInlineLimit` (see `references/toolchain-and-perf.md` §3). Keep dev-only extensions outside `src/` via `brand({ extensions: [...] })`.
- **SvelteKit (`vite.config.ts`):**
  - Plugins: `tailwindcss()`, `brandI18n({ sources: false })` (when `src/app.css` imports `@hmziqrs/brand-svelte/styles/sources.css`; omit `{ sources: false }` only if importing `./brand-sources.css`), `brandLucide({ packages: ["@lucide/svelte"] })`, `brandTextures()`, `sveltekit({ ... })`, and `brandPagefind()` (or `postbuild` running `pagefind --site build --output-path build/pagefind`).
  - `ssr: { external: ["@resvg/resvg-js"], noExternal: ["bits-ui", "svelte-sonner", "@hmziqrs/brand-core"] }`.
  - Filter the intentional keyboard-scroll tabindex warning in `sveltekit.compilerOptions.warningFilter`:
    ```ts
    warningFilter: (w) =>
      !(
        w.code === "a11y_no_noninteractive_tabindex" &&
        [
          "ui/message-scroller/message-scroller-viewport.svelte",
          "components/code-block.svelte",
          "components/copy-row.svelte",
        ].some((path) => (w.filename ?? "").endsWith(path))
      );
    ```
  - **`<head>` deduplication:** Remove hardcoded `<link rel="icon" href="/favicon.svg">` from `src/app.html` so `SiteHead` owns favicons. In the root layout, pass `canonical={head === undefined}` to `<LocalizedHead>` so pages passing custom `head` never emit duplicate canonicals.
- **`brand.config.ts`:** Configure `ui`/`web` (`paths: ["src"]`, `html: "dist"` or `"build"`, `stylesheet`, `profile: "hmziq"`, `enable: ["comments"]`), `repo` (`rules: ["suppressions"]`, `enable: ["comments"]`), and `i18n` (`enable: ["messages", "locale-links", "intl", "rtl", "literal-text"]`, `warn: ["rtl", "literal-text"]`, `exempt: { "*": ["**/paraglide/**"] }`) when `project.inlang/settings.json` exists.
- **Tailwind v4 stylesheets (zero legacy `base-*` classes; default `<html class="dark">`):**
  - Astro (`src/styles/app.css`): `@import "tailwindcss"; @import "#brand/styles/index.css";`
  - SvelteKit (`src/app.css`): `@import "tailwindcss"; @import "tw-animate-css"; @import "@hmziqrs/brand-core/theme.css"; @import "@hmziqrs/brand-svelte/styles/sources.css";`. For a smaller stylesheet, use `brandI18n()` without `{ sources: false }` and replace the last import with `@hmziqrs/brand-core/sources.css`, `@hmziqrs/brand-svelte/styles/variants.css` and the generated `./brand-sources.css`.

## 3. Page Rules & Social Images

- **Layout & standard pages:** One `Container size="wide"` per section (never nest); put reading measure (`max-w-[46rem]`) on text blocks. Full-page embeds use `min-height` (never fixed `100vh`) so `SiteFooter` never overlaps. Compose `standardLegalDocs`, `standardContactPage`, `standardNotFoundPage`, `standardFaqIntro` with `pagesMessages` from `#brand/pages.ts` (`@hmziqrs/brand-astro/pages.ts`) or `@hmziqrs/brand-svelte/pages`, passing `trailingSlash: site.trailingSlash`. Remove unused pricing pages/links. Render root `CHANGELOG.md` via `changelogPage` (`@hmziqrs/brand-core/changelog`).
- **Ask AI bar (opt-in):** Use `AskAiBar` (`@hmziqrs/brand-astro/blocks/content/ask-ai-bar.astro` or `@hmziqrs/brand-svelte/blocks/content/ask-ai-bar.svelte`, `variant="bar" | "compact" | "sentence"`) or `askAi` on `PostArticle`; prefers `.md` twins or `/llms.txt` automatically.
- **OG images & profile covers (`@hmziqrs/brand-core/og`):** Generate per-page 1200×630 PNGs at build time via `ogCardFor` + `renderOgPng` (or `renderOgPngAsync` with `@resvg/resvg-js` `renderAsync`, optional Sharp `encodePng` removing alpha for ~60% smaller PNGs, and SHA-256 disk cache in `node_modules/.cache/hmziq-brand/og`), served at `ogPathFor(path)` with `image: { src: ogPathFor(path), ...OG_SIZE, alt: title }`. Pass SVG logos via `site.og.logo` (`logoSize`, default `60`) or bitmap `{ data, mime }`, and photo backgrounds via `background: { data, mime, fade }`. Draw Facebook (1702×630) and X (1500×500) covers with `renderCoverPng` / `renderCoverPngAsync` + `COVER_SIZES`.

## 4. Localization, SEO, AI Endpoints, and Analytics

- **URLs & Inlang:** Serve base locale at `/` and others at `/<locale>/...` (never `localStorage`, cookies, or `?lang=`). Use `@hmziqrs/brand-core/dist/inlang-plugin.js` in `project.inlang/settings.json` (zero extra `@inlang/plugin-message-format` install needed; regional tags like `ar-SA`/`zh-CN` inherit packs automatically). Order `pathPattern`: brand packs → `messages/brand/{locale}.json` → project/page packs.
- **Middleware, hooks, & chrome:** Wire `createI18nMiddleware` (Astro; supports `strategy: "next-first" | "rewrite-first"` and `hasOwnRoute`) or `createI18nHandle` (`@hmziqrs/brand-svelte/i18n/handle`, `src/hooks.server.ts`) + `createLocalizedReroute` (`@hmziqrs/brand-svelte/i18n/reroute`, `src/hooks.ts`) on SvelteKit. Both default `skip` to `isStaticAssetPath` (`@hmziqrs/brand-core/i18n/routing`), so only add extra non-HTML paths (like `.md` twins or `/sitemap-*.xml`). Share one `[locale]` route tree (`#src/*`/`#lib/*`, zero `../`), default `LocaleSwitcher` URLs, `LocalizedHead`, and `localizedChrome` with `brandkit_pages_nav_*`. `SiteHead` emits normalized `og:locale` (`ogLocaleTag`) + `og:locale:alternate` and localizes feed links automatically.
- **Docs search & JSON-LD:** In docs layouts, include `<span class="sr-only" data-pagefind-ignore data-pagefind-meta="group">` and `data-pagefind-meta="locale" data-pagefind-filter="locale:${locale}"` for locale-filtered `DocsSearch`. Combine schemas with `jsonLdGraph(nodes)` and pass `{ locale, description }` to `docsJsonLd(site, crumbs, options)` (`@hmziqrs/brand-core/structured-data`).
- **Required static endpoints:**
  - `/sitemap-index.xml` → `/sitemap-0.xml` via one `localizedSitemap` call (`@hmziqrs/brand-core/i18n/routing`; supports per-entry `locales` and `mdTwin: true | ["en"]`; exclude raw/media/token paths; link in `<head>`).
  - `/robots.txt` via `robotsText` (`@hmziqrs/brand-core/i18n/routing`) naming `/sitemap-index.xml`, setting `ai: "allow" | "search-only" | "disallow"` (+ optional `groups`), and disallowing internal preview/frame routes.
  - `/feed.xml` (and localized `/:locale/feed.xml`), `/llms.txt`, `404.html`, and Markdown twins (`/*.md`, `/*.txt`) with `SiteHead` `twins={{ md, txt }}` and `baseLocale` passed to `llmsSectionsFromIndex`, `twinEntries`, and `pageMarkdown`/`pageText`.
  - Match all internal links to `trailingSlash` (`link-slash`) and omit drafts from production builds.
- **Analytics & Turnstile:** Mounted once by `SiteLayout`; configure via `site.ts` (`firebase`) or `.env.example` (`PUBLIC_ANALYTICS`, seven `PUBLIC_FIREBASE_*` keys, `PUBLIC_TURNSTILE_SITEKEY`). Opt out via `PUBLIC_ANALYTICS=false` or `firebase: false`. `firebase-analytics.ts` tracks `page_path`, `locale_change`, and `search.locale` automatically.
