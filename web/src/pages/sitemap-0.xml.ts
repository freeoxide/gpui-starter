import type { APIRoute } from "astro";
import { localizedSitemap } from "@hmziqrs/brand-core/i18n/routing";
import { siteIndex } from "../lib/site-index";
import site from "../site";

const lastmod = (date: Date | string | undefined) => (date ? new Date(date).toISOString().slice(0, 10) : undefined);

export const GET: APIRoute = async () => {
  const entries = (await siteIndex()).filter((entry) => !entry.path.startsWith("/tags/"));
  const urls = entries.map((entry) => ({
    path: entry.path,
    locales: entry.locales,
    lastmod: lastmod(entry.updated ?? entry.date),
  }));
  return new Response(
    localizedSitemap(urls, ["en"], {
      url: site.url,
      baseLocale: "en",
      basePath: site.basePath,
      trailingSlash: site.trailingSlash,
    }),
    {
      headers: { "content-type": "application/xml; charset=utf-8" },
    },
  );
};
