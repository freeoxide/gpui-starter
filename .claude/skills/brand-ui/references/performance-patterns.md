# UI Performance Patterns

Author components and pages with these lean defaults so bundles stay small and dev/SSR stays fast.

## 1. Icons & Visual Media

- **Built-in brand glyphs:** Import the 41 built-in company/chain logos from `@hmziqrs/brand-core/brand-icons` (`siGithub`, `siX`, `siNpm`, `siDiscord`, `siLinux`, etc.) for `<BrandIcon>` instead of installing `simple-icons`. If `simple-icons` is needed for an unlisted logo, exclude it from Vite `optimizeDeps`.
- **Lucide:** Import named icons from `@lucide/astro` or `@lucide/svelte` — `brand()` (Astro, rewriting both `@lucide/astro` and `@lucide/svelte`) and `brandLucide()` (SvelteKit) rewrite barrel imports to per-icon files automatically.
- **Shader textures & hero priority:**
  - `Mark` renders flat at `<= 20px` (`INGOT_FLAT_MAX = 20`) and loads smaller textures up to `56px` (cutting footer family textures from 379 KB to 80 KB).
  - Use `ShaderMaterial` `rendering="image"` for static surfaces (cacheable 480px/960px WebPs via `@hmziqrs/brand-textures`, zero GPU startup). Reserve `rendering="live"` for interactive scenes (shares a ref-counted WebGPU device/pipeline pool and uploads only a 4-byte time uniform per frame).
  - Put `loading="eager" fetchpriority="high"` only on the above-the-fold hero visual; keep other images lazy with explicit `sizes`.

## 2. Lazy Heavy Runtimes & Islands

- **Code blocks (`CodeBlock`, `CodeLines`):** SSR highlights synchronously with a shared Shiki instance + LRU cache; browser highlighting (`code-tokenize-browser.ts`) lazy-loads Shiki and grammars on demand (~2.1 KB initial footprint). `[data-slot="code-block"]` and `[data-slot="file-tree"]` isolate layout/style via `contain: layout style`.
- **Search, `cn`, analytics, motion:** `DocsSearch` prewarms Pagefind (`api.init?.()`) on pointer/focus and loads hits in parallel; `cn()` uses precompiled `brandCnTables` (`cn/engine`); Astro `FirebaseAnalytics` uses an inert JSON script + bundled module; motion/canvas surfaces auto-pause via `IntersectionObserver` and `visibilitychange`.
- **3D scenes (`Scene`):** `mountScene` dynamically imports `sceneLoaders[kind]()` and `./stage.ts` in parallel on mount, loading `three` lazily. Never eagerly import `three` in shared layouts.
- **Astro + Svelte hydration:** Use `client:visible` for below-the-fold islands (not `client:load`). For islands inside initially hidden tabs/panels, wrap `<Island client:only="svelte" />` in `<template>` and clone `tpl.content` on open (skips SSR and eager JS). Store dynamic demo/block registries as `() => import("...")` lazy loaders.

## 3. Tailwind Scanning Hygiene

- Import exact component subpaths (zero barrels, zero `../`) so Tailwind's `@source` graph covers only imported kit files.
- Add `@source not` in CSS for non-markup data files, `.d.ts` files, and generated `paraglide/` folders.
