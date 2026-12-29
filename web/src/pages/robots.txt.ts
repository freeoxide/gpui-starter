import { robotsText } from "@hmziqrs/brand-core/i18n/routing";
import type { APIRoute } from "astro";
import site from "#src/site";

const agentFiles = ["llms.txt", "llms-full.txt"].map((name) => `# ${name}: ${site.url}/${name}\n`).join("");

export const GET: APIRoute = () =>
  new Response(
    `${robotsText({ ai: "allow", sitemapUrl: `${site.url}/sitemap-index.xml` }).trimEnd()}\n\n${agentFiles}`,
    {
      headers: { "content-type": "text/plain; charset=utf-8" },
    },
  );
