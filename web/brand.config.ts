import { defineConfig } from "@hmziqrs/brand-check";

export default defineConfig({
  scopes: [
    {
      name: "web",
      paths: ["src"],
      html: "dist",
      stylesheet: "src/styles/global.css",
      profile: "hmziq",
      enable: ["comments"],
    },
    {
      name: "repo",
      paths: ["astro.config.ts", "brand.config.ts", "cloudflare.config.ts", "test"],
      rules: ["comments", "suppressions"],
    },
  ],
});
