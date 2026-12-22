import { getCollection } from "astro:content";
import {
  docsForLocale,
  docsSearchItems,
  docsSiteFromEntries,
  type DocsSearchItem,
  type DocsSiteData,
} from "@hmziqrs/brand-core/docs-reference";
import site from "../site";

const groups: Readonly<Record<string, readonly string[]>> = {
  "Getting started": ["index", "getting-started", "cli"],
  Features: [
    "themes",
    "i18n",
    "forms",
    "command-launcher",
    "notifications",
    "secure-storage",
    "gpui-query",
    "auto-updater",
    "crash-reporting",
    "diagnostics",
    "telemetry",
    "undo-redo",
    "single-instance",
    "websocket",
    "error-boundaries",
  ],
  Architecture: ["architecture", "routing", "testing", "performance"],
};

const placed = Object.entries(groups).flatMap(([group, slugs]) => slugs.map((slug) => ({ group, slug })));

export const docsEntries = () => getCollection("docs");

async function build(): Promise<DocsSiteData> {
  const entries = await docsEntries();
  const inputs = entries.map((entry) => {
    const order = placed.findIndex(({ slug }) => slug === entry.id);
    const group = placed[order]?.group;
    if (!group) throw new Error(`Add docs page "${entry.id}" to a group in src/lib/docs-site.ts.`);
    return {
      id: entry.id,
      locale: "en",
      slugPath: entry.id,
      filePath: `${entry.id}.md`,
      data: { title: entry.data.label, lede: entry.data.description, section: group, order },
    };
  });
  return docsSiteFromEntries(inputs, {
    product: site.name,
    base: site.url,
    github: site.github ?? "",
    branch: "master",
    contentDir: "web/src/content/docs",
    locales: ["en"],
    trailingSlash: site.trailingSlash,
  });
}

let cached: Promise<DocsSiteData> | undefined;

export function docsSite(): Promise<DocsSiteData> {
  cached ??= build();
  return cached;
}

export async function searchItems(): Promise<DocsSearchItem[]> {
  const { order, pages } = docsForLocale(await docsSite(), "en");
  const ordered = order.flatMap((slug) => pages[slug] ?? []);
  return docsSearchItems(ordered, "en", ({ slug }) => (slug ? `/docs/${slug}/` : "/docs/"));
}
