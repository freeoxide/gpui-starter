import { defineConfig } from "cf/config";

export default defineConfig({
  worker: {
    name: "gpui-starter",
    compatibilityDate: "2026-11-01",
    domains: ["gpui-starter.freeoxide.com"],
    workersDev: false,
    previewUrls: true,
    assets: {
      htmlHandling: "force-trailing-slash",
      notFoundHandling: "404-page",
    },
  },
});
