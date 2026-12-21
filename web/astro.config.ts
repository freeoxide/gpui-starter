import brand from "@hmziqrs/brand-astro/integration";
import { defineConfig } from "astro/config";
import site from "./src/site";

export default defineConfig({
  site: site.url,
  output: "static",
  trailingSlash: "always",
  integrations: [brand({ site: "./src/site.ts", check: "error", search: true })],
});
