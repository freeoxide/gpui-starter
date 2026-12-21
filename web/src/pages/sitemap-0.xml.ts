import type { APIRoute } from "astro";
import { localizedSitemap } from "@hmziqrs/brand-core/i18n/routing";
import { siteIndex } from "../lib/site-index";
import site from "../site";

export const GET: APIRoute = async () => {
  const entries = await siteIndex();
  const urls = entries.map((entry) => ({
    path: entry.path,
    locales: entry.locales,
    lastmod: entry.date ? new Date(entry.date).toISOString().slice(0, 10) : undefined,
  }));
  return new Response(localizedSitemap(urls, ["en"], { url: site.url, baseLocale: "en", basePath: site.basePath }), {
    headers: { "content-type": "application/xml; charset=utf-8" },
  });
};
