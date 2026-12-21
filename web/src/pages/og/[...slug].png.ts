import type { APIRoute, GetStaticPaths, InferGetStaticPropsType } from "astro";
import { pageCard } from "../../lib/og";
import { siteIndex } from "../../lib/site-index";

export const getStaticPaths = (async () => {
  const entries = await siteIndex();
  return entries
    .filter((entry) => entry.path !== "/")
    .map((entry) => ({ params: { slug: entry.slug }, props: { entry } }));
}) satisfies GetStaticPaths;

export const GET: APIRoute<InferGetStaticPropsType<typeof getStaticPaths>> = ({ props }) =>
  new Response(pageCard(props.entry), { headers: { "content-type": "image/png" } });
