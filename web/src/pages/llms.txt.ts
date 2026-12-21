import type { APIRoute } from "astro";
import { llmsSectionsFromIndex, llmsText } from "@hmziqrs/brand-core/llms";
import { siteIndex } from "../lib/site-index";
import site from "../site";

const install = "git clone https://github.com/freeoxide/gpui-starter.git gpui-app && cd gpui-app && cargo run";

export const GET: APIRoute = async () => {
  const sections = [{ title: "Install", note: install }, ...llmsSectionsFromIndex(await siteIndex(), { locale: "en" })];
  return new Response(llmsText({ name: site.name, description: site.description, url: site.url, sections }), {
    headers: { "content-type": "text/plain; charset=utf-8" },
  });
};
