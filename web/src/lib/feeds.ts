import { feedItems, type FeedChannel } from "@hmziqrs/brand-core/feed";
import { baseLocale } from "#src/lib/locale-paths";
import { siteIndex } from "#src/lib/site-index";
import site from "#src/site";

const FEED_POSTS = 30;

export async function blogFeed(selfUrl: string) {
  const channel: FeedChannel = {
    title: site.feeds?.title ?? site.name,
    link: `${site.url}/`,
    description: "Tutorials, framework comparisons and release notes for building Rust desktop apps with GPUI.",
    language: baseLocale,
    locale: baseLocale,
    selfUrl,
    author: site.author?.name,
  };
  return { channel, items: feedItems(await siteIndex(), { locale: baseLocale, site, limit: FEED_POSTS }) };
}
