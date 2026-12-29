import type { APIRoute } from "astro";
import { localizedPath } from "@hmziqrs/brand-core/i18n/routing";
import { rssFeed } from "@hmziqrs/brand-core/feed";
import { blogFeed } from "#src/lib/feeds";
import { baseLocale, localePaths, locales } from "#src/lib/locale-paths";

export async function getStaticPaths() {
  return localePaths(() => [{}]);
}

export const GET: APIRoute = async ({ params }) => {
  const locale = params.locale ?? baseLocale;
  const { channel, items } = await blogFeed(localizedPath("/feed.xml", locale, { locales, baseLocale }), locale);
  return new Response(rssFeed(channel, items), { headers: { "content-type": "application/rss+xml; charset=utf-8" } });
};
