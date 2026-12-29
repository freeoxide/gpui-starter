import { fileURLToPath } from "node:url";
import brand from "@hmziqrs/brand-astro/integration";
import { defineConfig } from "astro/config";
import site from "./src/site";

export default defineConfig({
  site: site.url,
  output: "static",
  trailingSlash: "always",
  prefetch: { defaultStrategy: "hover" },
  devToolbar: { enabled: false },
  integrations: [brand({ site: "./src/site.ts", check: "error", search: true })],
  vite: {
    resolve: {
      alias: { "#repo": fileURLToPath(new URL("..", import.meta.url)) },
    },
    optimizeDeps: {
      exclude: ["simple-icons"],
    },
    build: {
      assetsInlineLimit: (filePath) => (filePath.endsWith(".woff2") || filePath.endsWith(".woff") ? false : undefined),
    },
  },
});
