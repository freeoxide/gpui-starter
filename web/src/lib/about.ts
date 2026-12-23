import { site_about_accent } from "$paraglide/messages/site_about_accent.js";
import { site_about_how_async_body } from "$paraglide/messages/site_about_how_async_body.js";
import { site_about_how_async_link } from "$paraglide/messages/site_about_how_async_link.js";
import { site_about_how_async_title } from "$paraglide/messages/site_about_how_async_title.js";
import { site_about_how_heading } from "$paraglide/messages/site_about_how_heading.js";
import { site_about_how_launcher_body } from "$paraglide/messages/site_about_how_launcher_body.js";
import { site_about_how_launcher_link } from "$paraglide/messages/site_about_how_launcher_link.js";
import { site_about_how_launcher_title } from "$paraglide/messages/site_about_how_launcher_title.js";
import { site_about_how_layout_body } from "$paraglide/messages/site_about_how_layout_body.js";
import { site_about_how_layout_link } from "$paraglide/messages/site_about_how_layout_link.js";
import { site_about_how_layout_title } from "$paraglide/messages/site_about_how_layout_title.js";
import { site_about_how_navigation_body } from "$paraglide/messages/site_about_how_navigation_body.js";
import { site_about_how_navigation_link } from "$paraglide/messages/site_about_how_navigation_link.js";
import { site_about_how_navigation_title } from "$paraglide/messages/site_about_how_navigation_title.js";
import { site_about_how_themes_body } from "$paraglide/messages/site_about_how_themes_body.js";
import { site_about_how_themes_link } from "$paraglide/messages/site_about_how_themes_link.js";
import { site_about_how_themes_title } from "$paraglide/messages/site_about_how_themes_title.js";
import { site_about_how_updates_body } from "$paraglide/messages/site_about_how_updates_body.js";
import { site_about_how_updates_link } from "$paraglide/messages/site_about_how_updates_link.js";
import { site_about_how_updates_title } from "$paraglide/messages/site_about_how_updates_title.js";
import { site_about_paragraph_1 } from "$paraglide/messages/site_about_paragraph_1.js";
import { site_about_paragraph_2 } from "$paraglide/messages/site_about_paragraph_2.js";
import { site_about_rules_build_body } from "$paraglide/messages/site_about_rules_build_body.js";
import { site_about_rules_build_title } from "$paraglide/messages/site_about_rules_build_title.js";
import { site_about_rules_code_body } from "$paraglide/messages/site_about_rules_code_body.js";
import { site_about_rules_code_title } from "$paraglide/messages/site_about_rules_code_title.js";
import { site_about_rules_heading } from "$paraglide/messages/site_about_rules_heading.js";
import { site_about_rules_layers_body } from "$paraglide/messages/site_about_rules_layers_body.js";
import { site_about_rules_layers_title } from "$paraglide/messages/site_about_rules_layers_title.js";
import { site_about_title } from "$paraglide/messages/site_about_title.js";
import type { AboutPageData } from "@hmziqrs/brand-core/about-page";

export function aboutData(go: (href: string) => string): AboutPageData {
  return {
    title: site_about_title(),
    accent: site_about_accent(),
    paragraphs: [site_about_paragraph_1(), site_about_paragraph_2()],
    groups: [
      {
        id: "rules",
        heading: site_about_rules_heading(),
        cols: 3,
        items: [
          {
            icon: "code",
            title: site_about_rules_code_title(),
            body: site_about_rules_code_body(),
          },
          {
            icon: "rocket",
            title: site_about_rules_build_title(),
            body: site_about_rules_build_body(),
          },
          {
            icon: "layers",
            title: site_about_rules_layers_title(),
            body: site_about_rules_layers_body(),
          },
        ],
      },
      {
        id: "how",
        heading: site_about_how_heading(),
        cols: 3,
        items: [
          {
            title: site_about_how_layout_title(),
            body: site_about_how_layout_body(),
            links: [{ label: site_about_how_layout_link(), href: go("/docs/architecture/") }],
          },
          {
            title: site_about_how_navigation_title(),
            body: site_about_how_navigation_body(),
            links: [{ label: site_about_how_navigation_link(), href: go("/docs/routing/") }],
          },
          {
            title: site_about_how_launcher_title(),
            body: site_about_how_launcher_body(),
            links: [{ label: site_about_how_launcher_link(), href: go("/docs/command-launcher/") }],
          },
          {
            title: site_about_how_themes_title(),
            body: site_about_how_themes_body(),
            links: [{ label: site_about_how_themes_link(), href: go("/docs/themes/") }],
          },
          {
            title: site_about_how_async_title(),
            body: site_about_how_async_body(),
            links: [{ label: site_about_how_async_link(), href: go("/docs/gpui-query/") }],
          },
          {
            title: site_about_how_updates_title(),
            body: site_about_how_updates_body(),
            links: [{ label: site_about_how_updates_link(), href: go("/docs/auto-updater/") }],
          },
        ],
      },
    ],
  };
}
