# Toolchain, Runtime, and Performance Blueprint

Canonical runtime, TypeScript 7.1, linting, bundling, and test setup for `@hmziqrs/brand-*` sites.

## 1. Runtime & Packages

- **Bun 1.5+ primary (Node `>=24` only where required):** Set `"packageManager": "bun@1.5.0"` (or current 1.5.x). Use `bun install`, `bun add`, `bun run`, `bunx` — never `npm`/`npx`/`yarn`/`pnpm`/`node` for daily scripts. Published `@hmziqrs/brand-*` packages target Node `>=24` (e.g., CI deploy/publish).
- **Bun workspaces & catalogs:** Use `bun run --filter` / `--parallel` (no Turborepo). Centralize shared monorepo deps in root `workspaces.catalog` (`"catalog:"`), keeping `peerDependencies` explicit.
- **Matched versions:** Pin `@hmziqrs/brand-core`, `@hmziqrs/brand-astro` (or `@hmziqrs/brand-svelte`), `@hmziqrs/brand-textures`, and `@hmziqrs/brand-check` (devDep) to one version.
- **`bunfig.toml` `[install]`:** Set `minimumReleaseAge = 86400`, exclude all five `@hmziqrs/brand-*` packages in `minimumReleaseAgeExcludes`, and in Bun workspaces using Astro + `tsrs` set `linker = "hoisted"` (otherwise the isolated linker hides kit transitive deps like `tailwind-variants` and `@starwind-ui/astro`, dropping component props during typecheck):
  ```toml
  [install]
  linker = "hoisted"
  minimumReleaseAge = 86400
  minimumReleaseAgeExcludes = [
    "@hmziqrs/brand-core",
    "@hmziqrs/brand-textures",
    "@hmziqrs/brand-check",
    "@hmziqrs/brand-astro",
    "@hmziqrs/brand-svelte",
  ]
  ```
- **Imports:** Map `"#brand/*": "@hmziqrs/brand-astro/*"`, `"#src/*": "./src/*"`, `"#root/*": "./*"` in `package.json` `imports`. Never use `../` in apps or starters (`./` only for unavoidable sibling files like `./$types`).

## 2. TypeScript 7.1 (`tsrs`), Native Lint, and Format

- **Rust TS:** Pin `"typescript": "npm:tsrs@7.1.0"` and add root `"overrides": { "typescript": "npm:tsrs@7.1.0" }` so Go `typescript` never slips in transitively. Never install `@astrojs/check`.
- **Strict tsconfig:** Extend `@hmziqrs/brand-check/tsconfig.strict.json` after the framework's base tsconfig; drop legacy `"ignoreDeprecations": "6.0"`. Register `@astrojs/ts-content-mapper` (`extensions: [".astro"]`) or `@sveltejs/ts-content-mapper` (`include: ["src/**/*"]`) in `contentMappers`.
- **Bun native `[fmt]`/`[lint]`:** `bunx hmziq-brand init` writes `[fmt]` and `[lint]` (`typeAware = true`, `denyWarnings = true`) to `bunfig.toml`. Remove standalone `oxlint`, `oxlint-tsgolint`, `oxfmt`, `oxlint.config.*`, and `.oxfmtrc.json` on Bun.
- **Standard scripts:**
  - `fmt`: `bun fmt --no-script` | `fmt:check`: `bun fmt --no-script --check`
  - `lint`: `bun lint --no-script --type-aware --deny-warnings --report-unused-disable-directives-severity=error`
  - `typecheck`: `bun check --no-script -b` (pure TS/monorepo root), `astro sync && bun check --no-script --runExternalCode` (Astro), or `check`: `svelte-kit sync && svelte-check --tsconfig ./tsconfig.json --fail-on-warnings` (SvelteKit)
  - `brand:check`: `bunx --bun hmziq-brand check` | `brand:check:source`: `bunx --bun hmziq-brand check --no-html`
  - `i18n:check`: `bunx --bun hmziq-brand i18n --project project.inlang --outdir src/paraglide --strict` (`src/lib/paraglide` on SvelteKit)
  - `doctor`: `bunx --bun hmziq-brand doctor`
- **Published libraries (`tsdown`):** Build with `dts: true`, `sourcemap: process.env.SOURCEMAP === "1"`, and exclude `*.test.*`/`*.spec.*` from `dist/`. Private workspace packages need no build step.

## 3. Bundle, Build, and Dev Performance

Author-level UI perf rules (`brand-icons`, `ShaderMaterial`, `Scene`, `CodeBlock`, `client:visible` / `<template>` hidden islands, lazy `() => import(...)`, Tailwind `@source not`) live in `.agents/skills/brand-ui/references/performance-patterns.md`. Apply these config-level optimizations alongside them:

- **Icons & Lucide:** Use `@hmziqrs/brand-core/brand-icons` instead of installing `simple-icons`. If `simple-icons` is installed, add `vite.optimizeDeps.exclude: ["simple-icons"]`. Astro's `brand()` rewrites both `@lucide/astro` and `@lucide/svelte` automatically; SvelteKit must register `brandLucide({ packages: ["@lucide/svelte"] })` from `@hmziqrs/brand-core/vite`.
- **Fonts (never inlined):** In Astro, disable unused subsets via `fonts: { sans: true, mono: true, arabic: false }` (or `fonts: false`). In SvelteKit, install only the `@fontsource-variable/*` fonts used (`@hmziqrs/brand-svelte` bundles only `@fontsource/doto`). In both frameworks, exclude fonts from Vite's inline limit:
  ```ts
  build: {
    assetsInlineLimit: (filePath) => (filePath.endsWith(".woff2") || filePath.endsWith(".woff") ? false : undefined),
  }
  ```
- **Tailwind `@source`:** Avoid Astro `css: "all"` outside dynamic kit galleries; on SvelteKit use `brandSources()` or `@hmziqrs/brand-svelte/styles/sources.css`.
- **Astro prefetch & Svelte islands:** Enable `prefetch: { defaultStrategy: "hover" }` and `devToolbar: { enabled: false }`. When using `@astrojs/svelte`, unify module graphs so Svelte/bits-ui contexts never duplicate:
  ```ts
  vite: {
    resolve: { dedupe: ["bits-ui", "runed", "svelte-toolbelt"] },
    ssr: { noExternal: ["@hmziqrs/brand-svelte", "bits-ui", "svelte-sonner"] },
    environments: { prerender: { resolve: { noExternal: ["@hmziqrs/brand-svelte", "bits-ui", "svelte-sonner"] } } },
  }
  ```
- **SvelteKit aliases:** Put custom aliases (`$brand`) in Vite's top-level `resolve.alias`, never deprecated `sveltekit({ alias })`.
- **Fast Svelte tests (`happy-dom`):** Clean `document.body` and portals in a shared `test/preload.ts` instead of spawning `--isolate` processes, registering `sveltePlugin` before dynamically importing `@testing-library/svelte`:
  ```ts
  import { plugin } from "bun";
  import { afterEach } from "bun:test";
  import { sveltePlugin } from "@lostgradient/bun-plugin-svelte";

  await plugin(sveltePlugin({ generate: "client" }));
  const { cleanup } = await import("@testing-library/svelte");

  afterEach(() => {
    cleanup();
    document.body.removeAttribute("style");
    document.body.innerHTML = "";
  });
  ```
- **Local runners:** Stamp/cache generated outputs (Paraglide, `.astro`/`.svelte-kit`, dists) by input hash, and run independent check scripts in parallel with bounded concurrency (2–4 in CI, 4–6 locally) via `Bun.spawn`/`Bun.spawnSync`.

## 4. Legacy Cleanup

Delete during migration or modernization:

- **Packages:** `daisyui`, `@astrojs/tailwind`, `@astrojs/check`, Go `typescript`, standalone `oxlint`/`oxlint-tsgolint`/`oxfmt`, `turbo`, `parse5` (use `htmlparser2`), unused `shadcn-svelte` starter deps, `"esbuild"` from `trustedDependencies`, and unused `simple-icons` / `@inlang/plugin-message-format` (bundled in `@hmziqrs/brand-core/dist/inlang-plugin.js`).
- **Files:** `tailwind.config.*`, `oxlint.config.*`, `.oxfmtrc.json`, `turbo.json`, `.turbo/`, `.nvmrc`, `package-lock.json`/`yarn.lock`/`pnpm-lock.yaml`, old `public/favicon*`/`site.webmanifest` (once rendered family icons live in `icons.dir`), and static hand-made `og.png`.
- Never edit `node_modules/@hmziqrs/*`; fix kit gaps upstream in `hmziqrs/brand`.
