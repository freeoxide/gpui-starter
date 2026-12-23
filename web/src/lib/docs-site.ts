import { getCollection } from "astro:content";
import { parseLocaleSuffix } from "@hmziqrs/brand-core/content";
import {
  docsForLocale,
  docsSearchItems,
  docsSiteFromEntries,
  type DocsSearchItem,
  type DocsSiteData,
} from "@hmziqrs/brand-core/docs-reference";
import { localizedPath } from "@hmziqrs/brand-core/i18n/routing";
import { site_chrome_docs_group_architecture } from "$paraglide/messages/site_chrome_docs_group_architecture.js";
import { site_chrome_docs_group_features } from "$paraglide/messages/site_chrome_docs_group_features.js";
import { site_chrome_docs_group_getting_started } from "$paraglide/messages/site_chrome_docs_group_getting_started.js";
import { baseLocale, locales } from "#src/lib/locale-paths";
import site from "#src/site";

type DocsGroupId = "getting-started" | "features" | "architecture";

const groups: Readonly<Record<DocsGroupId, readonly string[]>> = {
  "getting-started": ["index", "getting-started", "cli"],
  features: [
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
  architecture: ["architecture", "routing", "testing", "performance"],
};

const groupLabel = (group: DocsGroupId, locale: string): string => {
  const opts = { locale: locale as "en" | "ar" | "zh" };
  if (group === "getting-started") return site_chrome_docs_group_getting_started({}, opts);
  if (group === "features") return site_chrome_docs_group_features({}, opts);
  return site_chrome_docs_group_architecture({}, opts);
};

const placed = (Object.entries(groups) as [DocsGroupId, readonly string[]][]).flatMap(([group, slugs]) =>
  slugs.map((slug) => ({ group, slug })),
);

export function parseDocsId(id: string): { locale: string; slugPath: string } {
  const parsed = parseLocaleSuffix(id, locales);
  const segments = parsed.slug.split("/").filter(Boolean);
  const first = segments[0] ?? "";
  const folderLocale = locales.find((code) => code.toLowerCase() === first.toLowerCase());
  const slugPath = folderLocale ? (segments.length > 1 ? segments.slice(1).join("/") : "index") : parsed.slug;
  return { locale: parsed.locale ?? folderLocale ?? baseLocale, slugPath };
}

type DocsCollectionEntry = Awaited<ReturnType<typeof getCollection<"docs">>>[number];

export async function docsRawEntries(): Promise<{ entry: DocsCollectionEntry; locale: string; slugPath: string }[]> {
  const list = await getCollection("docs");
  return list.map((entry) => {
    const parsed = parseDocsId(entry.id);
    return { entry, locale: parsed.locale, slugPath: parsed.slugPath };
  });
}

export async function docsEntries(locale: string = baseLocale): Promise<DocsCollectionEntry[]> {
  const raw = await docsRawEntries();
  return raw.filter((item) => item.locale === locale).map((item) => item.entry);
}

async function build(): Promise<DocsSiteData> {
  const raw = await docsRawEntries();
  const inputs = raw.map(({ entry, locale, slugPath }) => {
    const order = placed.findIndex(({ slug }) => slug === slugPath);
    const group = placed[order]?.group;
    if (!group) throw new Error(`Add docs page "${slugPath}" to a group in src/lib/docs-site.ts.`);
    return {
      id: entry.id,
      locale,
      slugPath,
      filePath: `${entry.id}.md`,
      data: { title: entry.data.label, lede: entry.data.description, section: groupLabel(group, locale), order },
    };
  });
  return docsSiteFromEntries(inputs, {
    product: site.name,
    base: site.url,
    github: site.github ?? "",
    branch: "master",
    contentDir: "web/src/content/docs",
    locales: [...locales],
    trailingSlash: site.trailingSlash,
  });
}

let cached: Promise<DocsSiteData> | undefined;

export function docsSite(): Promise<DocsSiteData> {
  cached ??= build();
  return cached;
}

export async function searchItems(locale: string = baseLocale): Promise<DocsSearchItem[]> {
  const { order, pages } = docsForLocale(await docsSite(), locale);
  const ordered = order.flatMap((slug) => pages[slug] ?? []);
  return docsSearchItems(ordered, locale, ({ slug }) =>
    localizedPath(slug ? `/docs/${slug}/` : "/docs/", locale, {
      locales,
      baseLocale,
      basePath: site.basePath,
      trailingSlash: site.trailingSlash,
    }),
  );
}
