import type { APIRoute } from "astro";
import { llmsFullText } from "@hmziqrs/brand-core/llms";
import { baseLocale } from "#src/lib/locale-paths";
import { siteIndex } from "#src/lib/site-index";
import site from "#src/site";

export const GET: APIRoute = async () =>
  new Response(llmsFullText({ name: site.name, url: site.url }, await siteIndex(), { locale: baseLocale }), {
    headers: { "content-type": "text/plain; charset=utf-8" },
  });
