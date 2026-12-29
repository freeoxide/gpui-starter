import { rename, rm, rmdir } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { localizedLocales } from "#src/lib/locale-paths";

const dist = fileURLToPath(new URL("../dist", import.meta.url));

const UNUSED_SEARCH_BUNDLES = [
  "pagefind-ui.js",
  "pagefind-ui.css",
  "pagefind-component-ui.js",
  "pagefind-component-ui.css",
  "pagefind-modular-ui.js",
  "pagefind-modular-ui.css",
  "pagefind-highlight.js",
];

async function placeNotFoundPage(locale: string): Promise<void> {
  // why: Cloudflare serves the nearest 404.html, and Astro only writes that file name at the root.
  await rename(`${dist}/${locale}/404/index.html`, `${dist}/${locale}/404.html`);
  await rmdir(`${dist}/${locale}/404`);
}

await Promise.all([
  ...UNUSED_SEARCH_BUNDLES.map((name) => rm(`${dist}/pagefind/${name}`, { force: true })),
  ...localizedLocales.map(placeNotFoundPage),
]);
