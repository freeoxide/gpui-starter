---
name: brand-migrate
description: Build a new site on, or migrate an existing Astro or SvelteKit site to, the @hmziqrs/brand-* design system. Covers setup, the family look, proof by screenshot, and Cloudflare Workers deploys.
---

# Put a site on `@hmziqrs/brand`

A site is done when it looks like part of the family next to `https://blog.hmziq.rs` and, for the landing page, `https://brand.hmziq.rs`. Passing checks do not show that. Three sites once passed every check and still needed about 13 rounds of corrections, because nobody compared them with a reference.

## 1. What the owner rejects

Every line below was shipped once and sent back. Do not ship it again, and never keep a rejected look as an option.

| Rejected                                                                          | Do this                                                                                                                                               | Caught by                             |
| --------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------- |
| A header that differs between pages or sites, or scrolls away                     | The kit `NavBar`, filled from `site.ts`, on every page including docs                                                                                 | `site-chrome`, `sticky-nav`           |
| A plain or different footer per site                                              | `<SiteFooter />` with the `hmziq` preset, the install command and the version (section 5)                                                             | `site-chrome`                         |
| An initiative's icon without its material, or a personal project's icon with one  | Initiative sites (freeoxide, `gpui-*`, supernsh, rustslop, oxlabs) use their material. Personal projects (hmziq, Blog, Labs, claude-multi) stay plain | `flat-mark`, `doctor`                 |
| Gray filled cards, gray bands                                                     | `Card` on the page background. Never override `--card` in a site                                                                                      | `gray-band`, `grey-surface`, `doctor` |
| Posts as plain vertical rows, on any page                                         | `PostList` pictures or cards, also on tag and category pages                                                                                          | `post-rows`                           |
| A heading on the left with its text on the right                                  | People read top to bottom: heading first, content below it                                                                                            | `split-heading`                       |
| A sentence under each section heading                                             | The heading, then the content                                                                                                                         | `section-lede`                        |
| Materials on text cards, bands or many surfaces                                   | A material only behind a real object, as in section 2. No tints, washes or glows                                                                      | `material-use`                        |
| A second version of something the kit already has: another card, FAQ or changelog | The one piece `hmziq-brand find` marks as the one to use                                                                                              | `hmziq-brand find`                    |
| A hero window with invented output, or a terminal posing as the app               | The real product: its real screens or real command output                                                                                             | Screenshots                           |
| Long pages of the same heading-plus-grid section                                  | Fewer sections with different layouts. Cut any section that says nothing new                                                                          | Screenshots                           |
| Search that opens empty                                                           | Open search, type a word from the docs, see results                                                                                                   | `empty-search`, by hand               |
| The template's favicon, or an old logo                                            | The family icon for this site's symbol                                                                                                                | `doctor`                              |
| Missing "by <maker>"                                                              | Leave `maker` to the preset. Never set it to `false`                                                                                                  | `doctor`                              |

## 2. What good looks like

The landing page at `https://brand.hmziq.rs` is the reference. Open it before designing one. Copy how it works, not its sections:

- **Mostly plain.** The page is black with thin outlined tiles. Color is rare, so it stands out.
- **A material is a stage.** It sits behind a real object: an app window, a phone, a code window. The caption goes on frosted glass or a solid plate, never on the material itself. In the kit this is `SurfaceTile`.
- **Frosted glass over the material.** Captions, commands and text panels on a material or a picture use `Glass`, so the surface shows through and the text stays readable. Also for search, menus and the fixed header. On the plain page it is only a gray box, which is rejected. Never frame an opaque window in glass: nothing shows through, so it reads as a thick border. Give the window `shadow-overlay` instead. Never put glass on glass or over a colored gradient (`glass-ground`).
- **Two materials at most.** One is the initiative's own (`copper-sweep` for freeoxide projects). A personal project has none of its own, so its icon stays plain. The second is quieter, such as the grayscale one behind the phone. No more than three material surfaces besides the hero.
- **Tiles differ in size and content.** A window, a number, a question list and a command sit together. A row of identical text cards is the look to avoid.
- **One solid orange tile and one orange closing band.** Each is a full, flat color.
- **The pieces.** The hero is `HeroShell`: the app window in its `aside` slot, the material in `stage`. As the first thing in `<main>` it runs behind the header, so the frosted bar has the material under it from the top. The closing call to action is `<Section band="orange">`. Do not use `ProductHero`, `BrandHero` or `Hero`.
- **Real screens, from real data.** When the repository holds the data behind a screen (theme files, locale strings, a module list), draw the window in HTML from those files at build time, so a new theme shows up without a new picture. Capture the real window only when there is no such data, once in dark and once in light, shown with `<ThemedImage image={{ src: light, alt }} dark={dark} />`. Never ship one screenshot per theme, and never invent output.
- **Few words.** One heading per section, content below it.

It is a starting point, not a limit. When a site finds something better and the owner approves it, put it in the kit and update this section, so the next site starts from there.

## 3. Before writing code

1. Install the latest published kit, the same version for every `@hmziqrs/brand-*` package. Do not start on an older one: fixes for rejected looks live in the kit.
2. Run `bunx hmziq-brand review --url <site>` on the current site, if there is one, and on both references. Open the images.
3. List what the site must contain: every page, post, doc, redirect, download and shipped binary or CLI. A new site also gets a blog. Request each download link: a migration once carried over links that had returned 404 for months.
4. If the site is not in the family roster (`packages/brand-core/src/presets/hmziq.ts`), add it there first with its symbol and, for an initiative, its material. Otherwise its siblings do not link to it.
5. **Several sites at once:** finish one, get the owner's approval on its screenshots, then use it as the reference for the rest. Do not run them in parallel from the start: three agents make three different headers.
6. **Handing work to another agent:** tell it to follow this whole file. Do not paste your own shorter list of checks. That is how the screenshot step was lost.

## 4. Runtime and packages

- **Bun 1.5+ only:** `packageManager: "bun@1.5.0"`. Use `bun install`, `bun add`, `bun run`, `bunx`. Never `npm`, `npx`, `yarn`, `pnpm`, or `node`. Remove `.nvmrc`, and `actions/setup-node` from every CI job except the one that runs `cf`, which needs Node 22.23+.
- **Monorepo orchestration:** Use native Bun workspaces (`bun run --filter <pkg> <script>`). Remove Turborepo (`turbo`, `turbo.json`, `.turbo`).
- **Matched versions:** pin `@hmziqrs/brand-core`, `@hmziqrs/brand-astro` (or `@hmziqrs/brand-svelte`), and `@hmziqrs/brand-check` (devDependency) to one version (workspace `catalog` in monorepos). Install `@hmziqrs/brand-textures`: the family footer shows initiative marks, which need it.
- **Testing an unpublished kit:** in `hmziqrs/brand`, run `bun scripts/ensure-built.ts`, then `bun pm pack --ignore-scripts --destination <new folder>` in each `packages/brand-*` folder the site uses. In the site's root `package.json`, point `overrides` for each package at its `file:<path>.tgz` and run `bun install`. Pack into a new folder each time. Never commit a `file:` path: remove the overrides and run `bun install` before you commit.
- **Icons and fonts on demand:** import the 41 built-in glyphs from `@hmziqrs/brand-core/brand-icons`; install `simple-icons` only if extra company logos are needed. SvelteKit apps install `@fontsource-variable/onest`, `@fontsource-variable/jetbrains-mono`, and `@fontsource-variable/noto-sans-arabic` directly as needed (`@hmziqrs/brand-svelte` only bundles `@fontsource/doto`).
- **Astro imports:** map `"#brand/*": "@hmziqrs/brand-astro/*"` in `package.json` `imports`.
- **Published packages only (`tsdown`):** Use `tsdown` (`dts: true`, `sourcemap: process.env.SOURCEMAP === "1"`) for published npm libraries emitting `dist/`; private internal TS workspaces do not need a build step.
- **Cleanup:** remove `daisyui`, `tailwind.config.*`, `@astrojs/tailwind`, standalone `oxlint`/`oxlint-tsgolint`/`oxfmt` packages (`oxlint.config.*`, `.oxfmtrc.json`), `turbo`/`turbo.json`, `.nvmrc`, and old `public/favicon*` / `public/site.webmanifest` once the family icons are in the `icons` folder that `site.ts` names. Open that folder and look: it must not hold the template's icons. Never edit `node_modules/@hmziqrs`; fix kit gaps in `hmziqrs/brand`.

## 5. Config and tooling

- **`site.ts` (`defineSite`):** `preset: hmziq`, then identity, `lang`, `url`, `basePath`, `nav`, `footer`, `socials`, `newsletter`, `feeds`, `og`, `icons: { dir: "./icons" }` (or `true`), `firebase`, `contactEmail`, and `sitemap: "/sitemap-index.xml"`. Use Paraglide message packs (`project.inlang/settings.json` + `messages/brand/{locale}.json`) or component `labels` props for copy overrides.
- **Install command and version:** set `footer.command` in `site.ts`. Take the version from the changelog, in the layout: `const { latest } = changelogSummary(markdown)` (`@hmziqrs/brand-core/changelog`), then `footer={{ status: { label: latest.v, href: "/changelog/" } }}` on `SiteLayout` and `DocsLayout`. Never type a version in `site.ts`.
- **`astro.config.ts`:** wire `brand({ site: "./src/site.ts", check: "error" })`; keep dev-only tools (e.g. `og-lab`) outside `src/` via `brand({ extensions: [...] })`.
- **`brand.config.ts`:** `web` scope (`paths`, `html: "dist"`, `stylesheet`, `profile: "hmziq"`, `enable: ["comments"]`) and `repo` scope for `["comments", "suppressions"]`.
- **Lint, format, types (`bunfig.toml`):** Put `[fmt]` and `[lint]` (`typeAware = true`, `denyWarnings = true`, matching `hmziqrs/brand/bunfig.toml`) in `bunfig.toml` instead of `oxlint.config.*` / `.oxfmtrc.json`. Extend `@hmziqrs/brand-check/tsconfig.strict.json` in `tsconfig.json`.
- **Scripts:** `lint` (`bun lint --no-script --type-aware --deny-warnings --report-unused-disable-directives-severity=error`), `fmt` (`bun fmt --no-script`), `fmt:check` (`bun fmt --no-script --check`), `brand:check` (`bunx --bun hmziq-brand check`), `brand:check:source` (`bunx --bun hmziq-brand check --no-html`), `i18n:check` (`bunx --bun hmziq-brand i18n --project <inlang> --outdir <paraglide> --strict`), `doctor` (`bunx --bun hmziq-brand doctor`), `check-types` (`bun check --no-script -p tsconfig.json` for TS projects; `astro check --minimumFailingSeverity hint` for Astro), `test`.
- **Agent rules & skills:** Ensure `AGENTS.md` (with `@AGENTS.md` in `CLAUDE.md`) and `.agents/skills/` + `.claude/skills/` copies of `brand-migrate` and `brand-ui` are present and up to date.

## 6. Stylesheet and tokens

- Tailwind v4 CSS only. Astro: `@import "tailwindcss";` + `@import "#brand/styles/index.css";`. SvelteKit: `@import "tailwindcss";`, `@import "tw-animate-css";`, `@import "@hmziqrs/brand-core/theme.css";`, `@import "@hmziqrs/brand-svelte/styles/sources.css";`. Use `@source not` to exclude non-markup data or `.d.ts` folders from scanning.
- Follow `skills/brand-ui/SKILL.md` §2 for tokens, radii, concentric nesting, and zero motion; remove legacy `base-*` classes.
- Default dark mode (`<html class="dark">`); light mode must work cleanly.

## 7. Page rules

Load `skills/brand-ui/SKILL.md` for shared discovery, import, token, motion, `above-h1`, `footer-form`, `duplicate-lede`, i18n, and comment rules. Additionally:

- **Footer:** the preset sets its look. Put subscribe forms in `<NewsletterBand />` or `/newsletter/`, never `SiteFooter`.
- **Visible ledes:** omit on `SitePage` and `LegalDocument` (`About`, `Contact`, `Categories`, `Tags`, `Changelog`, `Newsletter`, `Unsubscribe`, `Privacy`, `Terms`); keep descriptions in `<head>` meta. Use visible ledes on editorial articles (`PostArticle`, newsletter issues) and error/status pages (`404`, `500`).
- **Containers:** one `Container size="wide"` per section, aligned to header/footer; never nest. Put `max-w-[46rem]` on text elements, not page wrappers.
- **Full-page embeds** (e.g. `/api-docs`): use `min-height`, never fixed `100vh`, so `SiteFooter` never overlaps overflow.
- **URLs & SEO:** match internal links to trailing-slash canonical URLs; exclude drafts from production builds.
- **Localization:** use real locale URL prefixes (`/ar/...`, `/zh/...`, base locale at `/`). Never use `localStorage`, cookies, or `?lang=` query params. Wire `createI18nMiddleware`, `[locale]` routes, default `LocaleSwitcher` URLs (do not override `hrefFor` to `?lang=` or `#` outside isolated component demos), `localizedSitemap`, and `siteChrome` with `brandkit_pages_nav_*` so nav, footer, and CTA labels translate per locale.
- **Social images:** one per page (`shared-og`). The layout sets `image: { src: ogPathFor(path), ...OG_SIZE, alt: title }`, and the build draws each file at that path with `ogCardFor` and `renderOgPng`. All four are in `@hmziqrs/brand-core/og`.
- **Changelog:** single root `CHANGELOG.md` (Keep a Changelog) via `changelogPage` (`@hmziqrs/brand-core/changelog`), driving the footer badge and CI release deploys.

## 8. Deployment (Cloudflare Workers)

- Static assets-only Workers via `cf` (`cloudflare.config.ts`: `compatibilityDate: "2026-11-01"`, `previewUrls: true`, `htmlHandling: "force-trailing-slash"`, `notFoundHandling: "404-page"`; `domains` + `workersDev: false` with custom domain, else `workersDev: true`). Scripts: `deploy`, `deploy:preview` (`cf previews deploy`), `deploy:dry` (`cf deploy --dry-run`). Needs Node 22.23+, `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_ACCOUNT_ID`.
- `_redirects`: explicit status on every rule; rules run before assets. 301 `/sitemap.xml` to `/sitemap-index.xml`.
- `_headers`: CSP, HSTS, `X-Frame-Options: SAMEORIGIN`, `X-Content-Type-Options: nosniff`, `Referrer-Policy`, `Permissions-Policy` (`X-Robots-Tag: noindex` on staging only). Separate blocks from `/*`: immutable `/_astro/*` and `/_app/immutable/*`, revalidate `version.json` (SvelteKit), `86400` stale-while-revalidate for og/covers/fonts/media, `3600` for manifest/robots/sitemap/feed/llms, `/*.md` as `text/markdown`. CSP allows Firebase Analytics (`www.gstatic.com` scripts with `'unsafe-inline'`; `www.googleapis.com`, `firebaseinstallations.googleapis.com`, `www.google-analytics.com` connects; `www.google-analytics.com` images).
- **Analytics:** disclosed by default, mounted by `SiteLayout`. Configure via `site.ts` (`firebase`) or `.env.example` (`PUBLIC_ANALYTICS`, seven `PUBLIC_FIREBASE_*` keys, `PUBLIC_TURNSTILE_SITEKEY`); opt out with `PUBLIC_ANALYTICS=false` or `firebase: false`. Never mount page-local analytics. `firebase-analytics.ts` tracks locale automatically via `page_path` (e.g. `/ar/...`, `/zh/...`), `locale_change` (`from_locale` -> `to_locale`), and `search.locale`.
- **Infra:** `/sitemap-index.xml` pointing to `/sitemap-0.xml` (no raw/media/token paths, linked in `<head>`), `robots.txt` naming the index, `/feed.xml`, per-page OG images, markdown/text twins, `/llms.txt`, and `404.html`.
- **New projects:** `bun run new-project <svelte|astro> <folder>` (`--url`, `--domain`, `--worker`, `--redirects-file`, `--no-install`) scaffolds a static site and runs `hmziq-brand init`.
- **Standard pages:** use `standardLegalDocs`, `standardContactPage`, `standardNotFoundPage`, `standardFaqIntro` with `pagesMessages`; keep project strings in `messages/`. Remove pricing and its links when unused.
- **Pages cutover:** detach custom domain, delete leftover `CNAME` (`cf dns records delete`), deploy Worker, delete Pages project (`cf pages delete`).

## 9. Repository and workflow security

Follow `.github/REPOSITORY_STANDARD.md` for merge strategy, trigger trust boundaries, fork approval, Actions allowlist, default-branch environments and secrets, artifact verification, and passing event fields via `env:`.

## 10. Proof

Both parts are required. Checks cannot see most of section 1, and screenshots cannot see most of what checks find.

**Checks**, all passing on a fresh build: `lint`, `fmt:check`, `check-types`, `build`, `brand:check`, `i18n:check`, `doctor`, `test`. Fix a warning or explain it in the report. Never tell a reviewer to ignore a finding.

**Screenshots:** install Playwright first with `bun add -D playwright && bunx playwright install chromium`. `review` uses it when it is there. Without it, `review` falls back to `agent-browser`, which takes one page at a time. Then run `bunx hmziq-brand review` on the build. It captures the home page, a docs page, the blog index, a post, the changelog and the 404 at 1440 and 390 wide, dark and light, next to the reference sites, and the whole landing page of `https://brand.hmziq.rs`. If it lists pages it could not capture, run it again. Add tag, category and landing pages with `--path`.

1. Open every image. An image nobody opened proves nothing.
2. Compare with the reference and write one line per page: header, footer, cards, lists, headings, materials, mobile layout. Say what differs, not "looks right".
3. Fix each difference that the site's content does not explain, then capture again.
4. Use the page: open search and type, open the mobile menu, switch the theme, follow a tag link, copy a code block.

**Report** the per-page lines, the image folder, every difference left and why, and anything not checked. Do not write "matches the family" unless the side-by-side images show it.

When the owner corrects something, fix it on every page and sibling site, then fix the cause: remove the option from the kit first, a check second, a line in section 1 last.

## 11. Keeping up with the kit

The look lives in the kit, so a kit release changes every site. Do not restyle kit components or copy them into a site: a copy stops following the kit. Run `bunx hmziq-brand upgrade`, fix what the new version rejects, then repeat section 10.
