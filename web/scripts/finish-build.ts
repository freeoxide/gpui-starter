import { rm } from "node:fs/promises";
import { fileURLToPath } from "node:url";

const pagefind = fileURLToPath(new URL("../dist/pagefind", import.meta.url));

const UNUSED_SEARCH_BUNDLES = [
  "pagefind-ui.js",
  "pagefind-ui.css",
  "pagefind-component-ui.js",
  "pagefind-component-ui.css",
  "pagefind-modular-ui.js",
  "pagefind-modular-ui.css",
  "pagefind-highlight.js",
];

await Promise.all(UNUSED_SEARCH_BUNDLES.map((name) => rm(`${pagefind}/${name}`, { force: true })));
