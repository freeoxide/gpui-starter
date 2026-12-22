import type { APIRoute } from "astro";
import { llmsSectionsFromIndex, llmsText } from "@hmziqrs/brand-core/llms";
import { siteIndex } from "../lib/site-index";
import site from "../site";

const generate =
  "cargo install --git https://github.com/freeoxide/gpui-starter create-gpui-starter --locked && create-gpui-starter new my-app --preset standard --yes";
const install =
  "rustup toolchain install nightly-2026-10-31 && git clone https://github.com/freeoxide/gpui-starter.git gpui-app && cd gpui-app && rustup override set nightly-2026-10-31 && cargo run";

export const GET: APIRoute = async () => {
  const sections = [
    { title: "Install", note: install },
    { title: "Generate a project with chosen modules", note: generate },
    ...llmsSectionsFromIndex(await siteIndex(), { locale: "en" }),
  ];
  return new Response(
    llmsText({
      name: site.name,
      description: site.description,
      url: site.url,
      trailingSlash: site.trailingSlash,
      sections,
    }),
    {
      headers: { "content-type": "text/plain; charset=utf-8" },
    },
  );
};
