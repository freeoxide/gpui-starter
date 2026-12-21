import { defineMiddleware } from "astro:middleware";
import { ogPath } from "./lib/site-index";

// why: the kit's sidebar reads the docs index's empty slug as an external link.
const indexLink =
  /<a href="\/docs\/" target="_blank" rel="noopener noreferrer"((?:(?!<\/a>)[\s\S])*?)<svg(?:(?!<\/a>)[\s\S])*<\/a>/g;

// why: the kit emits anchor links with an empty sr-only span and no aria-label.
const headingAnchor = /<a\s+class="heading-anchor"((?:(?!>)[\s\S])*)>(?:\s*<span class="sr-only"><\/span>)?/g;

// why: the kit's DocsLayout always emits the site card and slashless docs links, and takes no prop for either.
export const onRequest = defineMiddleware(async ({ url }, next) => {
  const response = await next();
  const contentType = response.headers.get("content-type") ?? "";
  if (!contentType.includes("text/html")) return response;

  let html = (await response.text()).replace(headingAnchor, (_, attrs: string) => {
    const label = /\baria-label=/.test(attrs) ? "" : ' aria-label="Link to this section"';
    return `<a class="heading-anchor"${attrs}${label}>`;
  });

  if (/^\/docs\/(?:[\w-]+\/)*$/.test(url.pathname)) {
    html = html
      .replaceAll('/og.png"', `${ogPath(url.pathname)}"`)
      .replace(/href="(\/docs(?:\/[\w-]+)*)(#[^"]*)?"/g, (_, path: string, hash = "") => `href="${path}/${hash}"`)
      .replace(indexLink, '<a href="/docs/"$1</a>');
  }

  return new Response(html, response);
});
