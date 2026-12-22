import { standardNotFoundPage } from "@hmziqrs/brand-core/pages";
import { pagesMessages } from "#brand/pages.ts";
import site, { repo } from "../site";

export const headTitle = (title: string): string => (title.includes(site.name) ? title : `${title} · ${site.name}`);

export const notFoundPage = standardNotFoundPage(
  { siteName: site.name, siteUrl: site.url, updated: "2026-12-21", githubUrl: repo, trailingSlash: site.trailingSlash },
  pagesMessages,
  {
    pages: [
      { title: "Get started", dek: "Install Rust and run the app", meta: "", href: "/docs/getting-started/" },
      {
        title: "Project generator CLI",
        dek: "Create a project with the modules you pick",
        meta: "",
        href: "/docs/cli/",
      },
      { title: "Download", dek: "The latest release and builds of master", meta: "", href: "/download/" },
    ],
  },
);
