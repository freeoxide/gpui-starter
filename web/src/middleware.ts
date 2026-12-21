import { defineMiddleware } from "astro:middleware";
import { ogPath } from "./lib/site-index";

// why: the kit's sidebar reads the docs index's empty slug as an external link.
const indexLink =
  /<a href="\/docs\/" target="_blank" rel="noopener noreferrer"((?:(?!<\/a>)[\s\S])*?)<svg(?:(?!<\/a>)[\s\S])*<\/a>/g;

// why: the kit's DocsLayout always emits the site card and slashless docs links, and takes no prop for either.
export const onRequest = defineMiddleware(async ({ url }, next) => {
  const response = await next();
  if (!/^\/docs\/(?:[\w-]+\/)*$/.test(url.pathname)) return response;
  const html = (await response.text())
    .replaceAll('/og.png"', `${ogPath(url.pathname)}"`)
    .replace(/href="(\/docs(?:\/[\w-]+)*)"/g, 'href="$1/"')
    .replace(indexLink, '<a href="/docs/"$1</a>');
  return new Response(html, response);
});
