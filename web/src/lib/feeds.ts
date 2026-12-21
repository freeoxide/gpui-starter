import { feedItems, type FeedChannel } from "@hmziqrs/brand-core/feed";
import site from "../site";
import { siteIndex } from "./site-index";

export async function blogFeed(selfUrl: string) {
  const channel: FeedChannel = {
    title: site.feeds?.title ?? site.name,
    link: `${site.url}/`,
    description: "A production-ready Rust boilerplate for GPUI desktop apps. Build notes, tutorials, and deep dives.",
    language: "en",
    locale: "en",
    selfUrl,
    author: site.author?.name,
  };
  return { channel, items: feedItems(await siteIndex(), { locale: "en", site }) };
}
