import { render } from "astro:content";
import { localizedEntryPath, type SiteEntry } from "@hmziqrs/brand-core/site-index";
import { docsEntries, docsRawEntries } from "#src/lib/docs-site";
import { faqEntries, faqPath } from "#src/lib/faq";
import { baseLocale, hasLocalizedSitePath, locales } from "#src/lib/locale-paths";
import { countBy, postItems, postPath, publishedPosts, type BlogEntry } from "#src/lib/posts";
import { tagPath, topicOf, topicPath } from "#src/lib/topics";
import site from "#src/site";

const baseOnly = [baseLocale];

const page = (path: string, title: string, description?: string): SiteEntry => ({
  slug: path.replace(/^\/|\/$/g, ""),
  kind: "page",
  title,
  path,
  locales: hasLocalizedSitePath(path) ? [...locales] : baseOnly,
  body: "",
  ...(description ? { description } : {}),
});

const pages: SiteEntry[] = [
  page("/", site.name, site.description),
  page(
    "/download/",
    "Download",
    "The project generator for creating your own app, and the demo app for macOS, Windows and Linux.",
  ),
  page("/blog/", "Blog", "GPUI tutorials, framework comparisons and guides to building Rust desktop apps."),
  page("/faq/", "FAQ", "Common questions about gpui-starter, answered."),
  page("/changelog/", "Changelog", "What changed in each release."),
  page("/about/", "About", "Why gpui-starter exists, the rules its code follows and how it works."),
  page("/privacy/", "Privacy policy", "How the website and the desktop app handle your data."),
  page("/terms/", "Terms of use", "MIT license, no warranty, dependency notices and trademarks."),
  page("/tags/", "Tags", "Every blog tag."),
  page("/categories/", "Categories", "Every blog category."),
];

async function htmlOf(entry: BlogEntry): Promise<string | undefined> {
  await render(entry);
  return entry.rendered?.html;
}

async function blogIndex(): Promise<SiteEntry[]> {
  const posts = await publishedPosts();
  return Promise.all(
    posts.map(async (entry) => ({
      slug: `blog/${entry.id}`,
      kind: "blog",
      title: entry.data.title,
      description: entry.data.description,
      path: postPath(entry.id),
      locales: baseOnly,
      body: entry.body ?? "",
      html: await htmlOf(entry),
      date: entry.data.date,
      ...(entry.data.updated ? { updated: entry.data.updated } : {}),
      topic: topicOf(entry.id, entry.data.tags),
      tags: entry.data.tags,
    })),
  );
}

async function docsIndex(): Promise<SiteEntry[]> {
  const entries = await docsEntries(baseLocale);
  return entries.map((entry) => ({
    slug: entry.id === "index" ? "docs" : `docs/${entry.id}`,
    kind: "docs",
    title: entry.data.title,
    description: entry.data.description,
    path: entry.id === "index" ? "/docs/" : `/docs/${entry.id}/`,
    locales: [...locales],
    body: entry.body ?? "",
  }));
}

async function faqIndex(): Promise<SiteEntry[]> {
  const entries = await faqEntries();
  return entries.map((entry) => ({
    slug: `faq/${entry.id}`,
    kind: "faq",
    title: entry.data.question,
    description: entry.data.description,
    path: faqPath(entry.id),
    locales: baseOnly,
    body: entry.body ?? "",
    section: entry.data.category,
  }));
}

async function build(): Promise<SiteEntry[]> {
  const posts = await postItems();
  const topics = countBy(posts, (post) => (post.topic ? [post.topic] : []));
  const tags = countBy(posts, (post) => post.tags ?? []);
  return [
    ...pages,
    ...(await docsIndex()),
    ...(await blogIndex()),
    ...(await faqIndex()),
    ...topics.map(([topic]) => page(topicPath(topic), topic)),
    ...tags.map(([tag]) => page(tagPath(tag), tag)),
  ];
}

let cached: Promise<SiteEntry[]> | undefined;

export function siteIndex(): Promise<SiteEntry[]> {
  cached ??= build();
  return cached;
}

export async function localizedEntryFor(entry: SiteEntry, locale: string): Promise<SiteEntry> {
  if (locale === baseLocale || entry.kind !== "docs") return entry;
  const slugPath = entry.slug === "docs" ? "index" : entry.slug.replace(/^docs\//, "");
  const raw = (await docsRawEntries()).find((item) => item.locale === locale && item.slugPath === slugPath);
  if (!raw) return entry;
  return {
    ...entry,
    title: raw.entry.data.title,
    description: raw.entry.data.description,
    body: raw.entry.body ?? entry.body,
    path: localizedEntryPath(entry, locale, baseLocale),
  };
}
