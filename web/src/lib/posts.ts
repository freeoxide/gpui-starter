import { getCollection, type CollectionEntry } from "astro:content";
import { parseMarkdown } from "@hmziqrs/brand-core/markdown/extract";
import { artFor } from "@hmziqrs/brand-core/motion/line-art";
import type { PostItem } from "@hmziqrs/brand-core/vocabulary";
import { topicOf } from "#src/lib/topics";

export type BlogEntry = CollectionEntry<"blog">;

export const postPath = (id: string): string => `/blog/${id}/`;

export async function publishedPosts(): Promise<BlogEntry[]> {
  const posts = await getCollection("blog", (entry) => !entry.data.draft);
  return posts.toSorted((a, b) => b.data.date.valueOf() - a.data.date.valueOf());
}

async function toItem(entry: BlogEntry): Promise<PostItem> {
  const { minutes } = await parseMarkdown(entry.body ?? "");
  return {
    title: entry.data.title,
    summary: entry.data.description,
    date: entry.data.date.toISOString(),
    ...(entry.data.updated ? { updated: entry.data.updated.toISOString() } : {}),
    topic: topicOf(entry.id, entry.data.tags),
    tags: entry.data.tags,
    href: postPath(entry.id),
    minutes,
    art: artFor(entry.id),
  };
}

let cached: Promise<PostItem[]> | undefined;

export function postItems(): Promise<PostItem[]> {
  cached ??= publishedPosts().then((posts) => Promise.all(posts.map(toItem)));
  return cached;
}

export function countBy(items: readonly PostItem[], labelsOf: (item: PostItem) => readonly string[]) {
  const counts = new Map<string, number>();
  for (const label of items.flatMap(labelsOf)) counts.set(label, (counts.get(label) ?? 0) + 1);
  return [...counts].toSorted(([a], [b]) => a.localeCompare(b, "en"));
}
