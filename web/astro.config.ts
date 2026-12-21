import brand from "@hmziqrs/brand-astro/integration";
import { defineConfig } from "astro/config";

export default defineConfig({
  site: "https://gpui-starter.freeoxide.com",
  output: "static",
  trailingSlash: "always",
  integrations: [brand({ site: "./src/site.ts", check: "error", search: true })],
});
