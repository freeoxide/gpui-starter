# Upgrading & Modernizing an Existing Brand Site

Keep the visual system, perf fixes, and checks in the kit packages — never fork kit components into a site.

## 1. Automated Upgrade (`hmziq-brand upgrade`)

Run on a clean git tree (never commits/pushes; undo anytime with `git restore . && bun install`):

```sh
bunx --package @hmziqrs/brand-check@latest hmziq-brand upgrade --dry-run
bunx --package @hmziqrs/brand-check@latest hmziq-brand upgrade
```

`upgrade` automatically records baseline findings, aligns all `@hmziqrs/brand-*` versions in every tracked `package.json`, adds the `tsrs@7.1.0` patch a SvelteKit site needs, runs `bun install`, clears Astro/Vite/SvelteKit/Paraglide caches, refreshes all bundled skills (including `references/*.md`) up to the git root, runs typecheck/build/`check`/`doctor`, and prints only newly introduced findings. Read every `**Breaking:**` and `Migrate:` note in `CHANGELOG.md` across the version jump.

## 2. Modernization Index (Legacy Sites)

After upgrading, check which improvements the site predates and apply them from the canonical reference:

| Area                             | Adopt                                                                                                                           | Canonical spec                            |
| -------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------- |
| **TypeScript 7.1 (`tsrs`)**      | `typescript: "npm:tsrs@7.1.0"` + overrides, `ts-content-mapper`, `linker = "hoisted"` in workspaces, drop `@astrojs/check`      | `references/toolchain-and-perf.md` §1–§2  |
| **Bun 1.5 native lint/fmt**      | `[fmt]`/`[lint]` in `bunfig.toml` via `hmziq-brand init --force`; remove standalone `oxlint`/`oxfmt` packages & configs         | `references/toolchain-and-perf.md` §2, §4 |
| **Textures, icons, & Vite perf** | Install `@hmziqrs/brand-textures`, `brandLucide`, `brand-icons` (drop unused `simple-icons`), font `assetsInlineLimit`          | `references/toolchain-and-perf.md` §3     |
| **Social images & covers**       | Replace static `og.png` with `ogCardFor` + `renderOgPng`/`renderOgPngAsync` (+ Sharp `encodePng`) and `renderCoverPng`          | `references/site-architecture.md` §3      |
| **i18n, `SiteHead`, & AI/SEO**   | `inlang-plugin.js` (drop `@inlang/plugin-message-format`), `twins`, `robotsText({ ai })`, SvelteKit `<head>` dedupe, `AskAiBar` | `references/site-architecture.md` §2, §4  |
| **`_headers` CSP & caching**     | 2-year HSTS, Pagefind WASM + `blob:` CSP, `! Cache-Control` detaches, `stale-if-error`, immutable assets placed last            | `references/deploy-and-ci.md` §2          |
| **Parallel CI & Node `>=24`**    | Parallel jobs, single-job cache save, `tsbuildinfo`/`site-dist` cache, PR artifact reuse, `cache-sweep.yml`, Node 24 deploy     | `references/deploy-and-ci.md` §1, §3      |
| **Vite security**                | Ensure `vite >= 8.4.5` (`bun update vite`) to avoid Vite 8.3.0–8.3.6 dev-server RCE (GHSA-p4f5-76q4-ffq7)                       | `bun update vite`                         |
| **TLA+ specs (if any)**          | Replace `tla2tools.jar` and Java with `everystate`                                                                              | `references/toolchain-and-perf.md` §5     |

## 3. Testing an Unpublished Kit Locally

1. In `hmziqrs/brand`, build and pack into a **brand-new temp directory** (reusing a folder leaves stale tarballs):
   ```sh
   bun scripts/ensure-built.ts
   OUT=$(mktemp -d)
   for pkg in brand-core brand-textures brand-check brand-astro; do
     (cd "packages/$pkg" && bun pm pack --ignore-scripts --destination "$OUT")
   done
   ```
   (Add or swap `brand-svelte` as needed.)
2. Point `@hmziqrs/brand-*` in the site's root `package.json` `overrides` to `file:<OUT>/<tarball>.tgz`, run `bun install`, and verify.
3. **Before committing:** Remove all `file:` overrides and re-run `bun install`.

## 4. Re-Verify

Finish with `SKILL.md` §4: full automated checks on a fresh build AND opened side-by-side screenshots from `bunx hmziq-brand review`.
