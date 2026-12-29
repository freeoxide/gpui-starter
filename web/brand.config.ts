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
    {
      name: "i18n",
      paths: ["src"],
      rules: [],
      enable: ["messages", "locale-links", "intl", "rtl", "literal-text"],
      warn: ["rtl", "literal-text"],
      exempt: {
        "*": ["**/paraglide/**"],
        "literal-text": [
          "**/components/home/AppScreen.astro",
          "**/components/home/AppWindow.astro",
          "**/pages/{blog,categories,faq,tags}/**",
          "**/pages/{changelog,privacy,terms}.astro",
        ],
      },
    },
  ],
});
