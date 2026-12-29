import { pageMarkdown, twinEntries } from "@hmziqrs/brand-core/twins";
import type { APIRoute, GetStaticPaths, InferGetStaticPropsType } from "astro";
import { baseLocale } from "#src/lib/locale-paths";
import { localizedEntryFor, siteIndex } from "#src/lib/site-index";
import site from "#src/site";

export const getStaticPaths = (async () => {
  const entries = (await siteIndex()).filter((entry) => entry.body);
  return twinEntries({ entries, baseLocale }).map((twin) => ({
    params: { slug: twin.md.replace(/^\/+|\.md$/g, "") },
    props: { twin },
  }));
}) satisfies GetStaticPaths;

export const GET: APIRoute<InferGetStaticPropsType<typeof getStaticPaths>> = async ({ props: { twin } }) => {
  const entry = await localizedEntryFor(twin.entry, twin.locale);
  return new Response(pageMarkdown({ site: { ...site, baseLocale }, entry, locale: twin.locale }), {
    headers: { "content-type": "text/markdown; charset=utf-8" },
  });
};
