import { pageText, twinEntries } from "@hmziqrs/brand-core/twins";
import type { APIRoute, GetStaticPaths, InferGetStaticPropsType } from "astro";
import { siteIndex } from "../lib/site-index";
import site from "../site";

export const getStaticPaths = (async () => {
  const entries = (await siteIndex()).filter((entry) => entry.body);
  return twinEntries(entries).map((twin) => ({
    params: { slug: twin.txt.replace(/^\/+|\.txt$/g, "") },
    props: { twin },
  }));
}) satisfies GetStaticPaths;

export const GET: APIRoute<InferGetStaticPropsType<typeof getStaticPaths>> = ({ props: { twin } }) =>
  new Response(pageText({ site, entry: twin.entry, locale: twin.locale }), {
    headers: { "content-type": "text/plain; charset=utf-8" },
  });
