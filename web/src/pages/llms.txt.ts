import type { APIRoute } from "astro";
import { llmsSectionsFromIndex, llmsText } from "@hmziqrs/brand-core/llms";
import { baseLocale } from "#src/lib/locale-paths";
import { siteIndex } from "#src/lib/site-index";
import site from "#src/site";

const generate = "cargo install gpui-starter --locked && gpui-starter new my-app --preset standard --yes";
const install =
  "rustup toolchain install nightly-2026-10-31 && git clone https://github.com/freeoxide/gpui-starter.git gpui-app && cd gpui-app && rustup override set nightly-2026-10-31 && cargo run";

export const GET: APIRoute = async () => {
  const sections = [
    { title: "Install", note: install },
    { title: "Generate a project with chosen modules", note: generate },
    ...llmsSectionsFromIndex(await siteIndex(), { locale: baseLocale, baseLocale }),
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
