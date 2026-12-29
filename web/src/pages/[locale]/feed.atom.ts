import type { APIRoute } from "astro";
import { localizedPath } from "@hmziqrs/brand-core/i18n/routing";
import { atomFeed } from "@hmziqrs/brand-core/feed";
import { blogFeed } from "#src/lib/feeds";
import { baseLocale, localePaths, locales } from "#src/lib/locale-paths";

export async function getStaticPaths() {
  return localePaths(() => [{}]);
}

export const GET: APIRoute = async ({ params }) => {
  const locale = params.locale ?? baseLocale;
  const { channel, items } = await blogFeed(localizedPath("/feed.atom", locale, { locales, baseLocale }), locale);
  return new Response(atomFeed(channel, items), { headers: { "content-type": "application/atom+xml; charset=utf-8" } });
};
