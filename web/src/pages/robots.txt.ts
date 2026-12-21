import type { APIRoute } from "astro";
import { robotsText } from "@hmziqrs/brand-core/i18n/routing";
import site from "../site";

export const GET: APIRoute = () =>
  new Response(robotsText({ sitemapUrl: `${site.url}/sitemap-index.xml` }), {
    headers: { "content-type": "text/plain; charset=utf-8" },
  });
