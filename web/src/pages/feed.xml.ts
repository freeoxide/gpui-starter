import type { APIRoute } from "astro";
import { rssFeed } from "@hmziqrs/brand-core/feed";
import { blogFeed } from "#src/lib/feeds";

export const GET: APIRoute = async () => {
  const { channel, items } = await blogFeed("/feed.xml");
  return new Response(rssFeed(channel, items), { headers: { "content-type": "application/rss+xml; charset=utf-8" } });
};
