import type { NotFoundPageData } from "@hmziqrs/brand-core/not-found-page";
import { standardNotFoundPage } from "@hmziqrs/brand-core/pages";
import { pagesMessages } from "#brand/pages.ts";
import site, { repo } from "#src/site";
import { brandkit_pages_nav_get_started } from "$paraglide/messages/brandkit_pages_nav_get_started.js";
import { site_chrome_footer_generator } from "$paraglide/messages/site_chrome_footer_generator.js";
import { site_chrome_nav_download } from "$paraglide/messages/site_chrome_nav_download.js";
import { site_chrome_not_found_download } from "$paraglide/messages/site_chrome_not_found_download.js";
import { site_chrome_not_found_generator } from "$paraglide/messages/site_chrome_not_found_generator.js";
import { site_chrome_not_found_start } from "$paraglide/messages/site_chrome_not_found_start.js";

export const headTitle = (title: string): string => (title.includes(site.name) ? title : `${title} · ${site.name}`);

export function notFoundPage(go: (href: string) => string): NotFoundPageData {
  const page = standardNotFoundPage(
    {
      siteName: site.name,
      siteUrl: site.url,
      updated: "2026-12-21",
      githubUrl: repo,
      trailingSlash: site.trailingSlash,
    },
    pagesMessages,
    {
      pages: [
        {
          title: brandkit_pages_nav_get_started(),
          dek: site_chrome_not_found_start(),
          meta: "",
          href: go("/docs/getting-started/"),
        },
        {
          title: site_chrome_footer_generator(),
          dek: site_chrome_not_found_generator(),
          meta: "",
          href: go("/docs/cli/"),
        },
        { title: site_chrome_nav_download(), dek: site_chrome_not_found_download(), meta: "", href: go("/download/") },
      ],
    },
  );
  return {
    ...page,
    home: page.home && { ...page.home, href: go(page.home.href) },
    docs: page.docs && { ...page.docs, href: go(page.docs.href) },
  };
}
