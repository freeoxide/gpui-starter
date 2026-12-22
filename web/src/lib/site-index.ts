import { render } from "astro:content";
import type { SiteEntry } from "@hmziqrs/brand-core/site-index";
import site from "../site";
import { docsEntries } from "./docs-site";
import { faqEntries, faqPath } from "./faq";
import { countBy, postItems, postPath, publishedPosts, type BlogEntry } from "./posts";
import { tagPath, topicOf, topicPath } from "./topics";

const locales = ["en"];

const page = (path: string, title: string, description?: string): SiteEntry => ({
  slug: path.replace(/^\/|\/$/g, ""),
  kind: "page",
  title,
  path,
  locales,
  body: "",
  ...(description ? { description } : {}),
});

const pages: SiteEntry[] = [
  page("/", site.name, site.description),
  page("/download/", "Download", "The latest macOS release, plus debug builds of master for macOS, Linux and Windows."),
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
      locales,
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
  const entries = await docsEntries();
  return entries.map((entry) => ({
    slug: entry.id === "index" ? "docs" : `docs/${entry.id}`,
    kind: "docs",
    title: entry.data.title,
    description: entry.data.description,
    path: entry.id === "index" ? "/docs/" : `/docs/${entry.id}/`,
    locales,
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
    locales,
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

export const ogPath = (path: string): string => (path === "/" ? "/og.png" : `/og${path.replace(/\/$/, "")}.png`);

export const ogImage = (path: string, alt: string) => ({ src: ogPath(path), width: 1200, height: 630, alt });
