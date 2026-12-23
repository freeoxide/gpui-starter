import type { APIRoute } from "astro";
import { atomFeed } from "@hmziqrs/brand-core/feed";
import { blogFeed } from "#src/lib/feeds";

export const GET: APIRoute = async () => {
  const { channel, items } = await blogFeed("/feed.atom");
  return new Response(atomFeed(channel, items), { headers: { "content-type": "application/atom+xml; charset=utf-8" } });
};
