# Cloudflare Workers Deploy & Parallel GitHub Actions CI

Deploy static brand sites as Cloudflare Workers with static assets (`cf`) and wire a fast, cached, parallel GitHub Actions pipeline.

## 1. Cloudflare Workers (`cf`)

- **`cloudflare.config.ts`** (omit `domains` and set `workersDev: true` until a custom domain is attached):
  ```ts
  import { defineConfig } from "cf/config";

  export default defineConfig({
    worker: {
      name: "<worker-slug>",
      compatibilityDate: "2026-11-01",
      domains: ["example.com"],
      workersDev: false,
      previewUrls: true,
      assets: { htmlHandling: "force-trailing-slash", notFoundHandling: "404-page" },
    },
  });
  ```
- **Scripts (`package.json`):** `deploy`: `bun run build && cf deploy ./dist` (`./build` on SvelteKit), `deploy:preview`: `... && cf previews deploy ./dist`, `deploy:dry`: `... && cf deploy ./dist --dry-run`.
- **Runtime & secrets:** `cf` needs Node `>=24` (install Node 24 **only** in deploy/publish jobs, never in lint/test/types/build) plus `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` as `cloudflare` environment secrets.
- **Static deploy optimizations (optional assembly step before `cf deploy`):**
  - Prefer `public/_redirects` (`301`) over Astro `redirects` so Cloudflare serves edge HTTP 301s instead of HTML meta-refresh stubs.
  - Prune unused Pagefind UI bundles (`pagefind-ui.*`, `pagefind-component-ui.*`, `pagefind-highlight.*`, `pagefind-modular-ui.*`). Keep `pagefind-worker.js`: `pagefind.js` loads it, and without it search runs on the main thread.
  - Inject Early Hints (`Link: </_astro/app.<hash>.css>; rel=preload; as=style`, primary Latin `onest` `.woff2` on `/*`, and `noto-sans-arabic` `.woff2` on `/ar/*`) into assembled `_headers`.
- **Pages cutover:** Detach domain from Pages, delete leftover `CNAME` (`cf dns records delete`), deploy Worker, delete Pages project (`cf pages delete`).

## 2. `_redirects` and `_headers`

Place in `public/` (Astro) or `static/` (SvelteKit).

- **`_redirects`:** Every rule needs an explicit status (`301`/`302`/`303`/`307`/`308`/`200`), runs before static assets, and always includes `/sitemap.xml /sitemap-index.xml 301`.
- **`_headers`:** 2-year HSTS, Pagefind WASM CSP (`'wasm-unsafe-eval'` + `worker-src 'self'`), `img-src blob:` for client-drawn previews, Firebase/GA hosts, `X-Robots-Tag: noindex` on raw/iframe preview routes (or staging only), `! Cache-Control` / `! Content-Type` detaches on every override block, `stale-if-error`, and `/_astro/*` (or `/_app/immutable/*` + `/version.json` `max-age=0, must-revalidate` on SvelteKit) placed last:

```text
/*
  Strict-Transport-Security: max-age=63072000; includeSubDomains
  X-Content-Type-Options: nosniff
  X-Frame-Options: SAMEORIGIN
  Content-Security-Policy: default-src 'self'; script-src 'self' https://www.gstatic.com https://www.googletagmanager.com 'unsafe-inline' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob: https://*.google-analytics.com https://*.googletagmanager.com; font-src 'self' data:; connect-src 'self' https://www.gstatic.com https://www.googleapis.com https://*.google-analytics.com https://*.analytics.google.com https://*.googletagmanager.com https://firebase.googleapis.com https://firebaseinstallations.googleapis.com https://firebaseremoteconfig.googleapis.com; worker-src 'self'; frame-ancestors 'self'; base-uri 'self'; form-action 'self'; object-src 'none'; upgrade-insecure-requests
  Referrer-Policy: strict-origin-when-cross-origin
  Permissions-Policy: camera=(), microphone=(), geolocation=(), payment=(), usb=()
  Cross-Origin-Opener-Policy: same-origin
  Cache-Control: public, max-age=0, must-revalidate

/og.png
  ! Cache-Control
  Cache-Control: public, max-age=86400, stale-while-revalidate=604800, stale-if-error=604800
/og/*
  ! Cache-Control
  Cache-Control: public, max-age=86400, stale-while-revalidate=604800, stale-if-error=604800
/covers/*
  ! Cache-Control
  Cache-Control: public, max-age=86400, stale-while-revalidate=604800, stale-if-error=604800
/fonts/*
  ! Cache-Control
  Cache-Control: public, max-age=86400, stale-while-revalidate=604800, stale-if-error=604800
/favicon*
  ! Cache-Control
  Cache-Control: public, max-age=86400, stale-while-revalidate=604800, stale-if-error=604800
/icon-*.png
  ! Cache-Control
  Cache-Control: public, max-age=86400, stale-while-revalidate=604800, stale-if-error=604800
/apple-touch-icon.png
  ! Cache-Control
  Cache-Control: public, max-age=86400, stale-while-revalidate=604800, stale-if-error=604800
/maskable-512.png
  ! Cache-Control
  Cache-Control: public, max-age=86400, stale-while-revalidate=604800, stale-if-error=604800

/site.webmanifest
  ! Cache-Control
  Cache-Control: public, max-age=3600, stale-while-revalidate=86400, stale-if-error=86400
/robots.txt
  ! Cache-Control
  Cache-Control: public, max-age=3600, stale-while-revalidate=86400, stale-if-error=86400
/sitemap*.xml
  ! Cache-Control
  Cache-Control: public, max-age=3600, stale-while-revalidate=86400, stale-if-error=86400
/feed.xml
  ! Cache-Control
  Cache-Control: public, max-age=3600, stale-while-revalidate=86400, stale-if-error=86400
/feed.atom
  ! Cache-Control
  Cache-Control: public, max-age=3600, stale-while-revalidate=86400, stale-if-error=86400
/:locale/feed.xml
  ! Cache-Control
  Cache-Control: public, max-age=3600, stale-while-revalidate=86400, stale-if-error=86400
/:locale/feed.atom
  ! Cache-Control
  Cache-Control: public, max-age=3600, stale-while-revalidate=86400, stale-if-error=86400
/llms*.txt
  ! Cache-Control
  Cache-Control: public, max-age=3600, stale-while-revalidate=86400, stale-if-error=86400

/*.md
  ! Cache-Control
  Cache-Control: public, max-age=3600, stale-while-revalidate=86400, stale-if-error=86400
  ! Content-Type
  Content-Type: text/markdown; charset=utf-8
/*.txt
  ! Cache-Control
  Cache-Control: public, max-age=3600, stale-while-revalidate=86400, stale-if-error=86400
  ! Content-Type
  Content-Type: text/plain; charset=utf-8

/pagefind/pagefind.js
  ! Cache-Control
  Cache-Control: public, max-age=3600, stale-while-revalidate=86400
/pagefind/pagefind-entry.json
  ! Cache-Control
  Cache-Control: public, max-age=0, must-revalidate
/pagefind/wasm.*.pagefind
  ! Cache-Control
  Cache-Control: public, max-age=3600, stale-while-revalidate=86400
/pagefind/fragment/*
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable
/pagefind/index/*
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable
/pagefind/*.pf_meta
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable

/_brand/textures/*
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable
/_astro/*
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable
```

## 3. Parallel GitHub Actions CI & Security Baseline

- **Composite setup (`.github/actions/setup/action.yml`):** `oven-sh/setup-bun@v2` (`bun-version-file: package.json`, `no-cache: true`), opt-in `with-node: "false"` (true only for deploy/publish), restore `~/.bun/install/cache` by `bun.lock` SHA-256, save caches on **one job only** (`save-cache: "true"` on `lint`) to prevent `actions/cache/save@v6` races, optional content-addressed `dist-*` cache + `BRAND_ALREADY_BUILT=1` in monorepos, then `bun install --frozen-lockfile`.
- **Parallel `.github/workflows/ci.yml`:**
  - Minimal permissions (`contents: read`, `actions: read`), concurrency `ci-${{ github.ref == 'refs/heads/master' && github.run_id || github.ref }}` (`cancel-in-progress: true`), `persist-credentials: false` on `actions/checkout@v7`.
  - Run `lint` (`fmt:check`, `bun lint`, `brand:check:source`, `i18n:check`), `types` (cache `*.tsbuildinfo`), `tests` (split suites >30s), and `build` in parallel.
  - Content-addressed `site-dist-*` cache from `git rev-parse` of `src`, `public`/`static`, `messages`, `project.inlang`, config files, `bun.lock`, `package.json` — skip rebuild on hit and run post-build checks directly.
  - Upload `site-${{ HEAD^{tree} }}` (`compression-level: 1`, `retention-days: 1`, `include-hidden-files: true`). On default-branch push, reuse an already-verified same-repo PR artifact (`.workflow_run.repository_id == .head_repository_id`, never forks) once checks pass, and verify the commit is still the default-branch tip (`gh api repos/$GITHUB_REPOSITORY/commits/<default> --jq .sha`) before deploying under `environment: cloudflare` + `concurrency: { group: cloudflare }`.
- **Dockerfile:** With `patchedDependencies` in `package.json` (every SvelteKit site on `tsrs@7.1.0`), add `COPY patches ./patches` before `bun install`, or the install stops with "patch file not found".
- **Cache sweep (`.github/workflows/cache-sweep.yml`):** Daily cron (`17 3 * * *`) + `workflow_dispatch` (`actions: write` on the job only, `set -euo pipefail`, and a failed delete fails the job unless the cache is already gone) pruning via `gh cache list --limit 1000`: keep newest 3 `bun-install-*`, 5 `dist-*`/`tsbuildinfo-*`, 3 `site-dist-*`; delete entries untouched >5 days.
- **Repository security baseline:** Merge commits only (squash/rebase off); fork PRs read-only with no secrets (never `pull_request_target`); pass GitHub event fields through `env:` (never inline in `run:`); explicit action allowlist (`oven-sh/setup-bun@*`, verified marketplace off); `cloudflare`/`npm` environments locked to default branch with environment secrets; default-branch ruleset requiring `lint` + `types` and blocking deletion/force-push.
