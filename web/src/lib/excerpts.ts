import type { CodeLanguage } from "@hmziqrs/brand-core/data";
import { site_home_tab_forms } from "$paraglide/messages/site_home_tab_forms.js";
import { site_home_tab_forms_link } from "$paraglide/messages/site_home_tab_forms_link.js";
import { site_home_tab_i18n } from "$paraglide/messages/site_home_tab_i18n.js";
import { site_home_tab_i18n_link } from "$paraglide/messages/site_home_tab_i18n_link.js";
import { site_home_tab_notify } from "$paraglide/messages/site_home_tab_notify.js";
import { site_home_tab_notify_link } from "$paraglide/messages/site_home_tab_notify_link.js";
import { site_home_tab_query } from "$paraglide/messages/site_home_tab_query.js";
import { site_home_tab_query_link } from "$paraglide/messages/site_home_tab_query_link.js";
import { site_home_tab_routing } from "$paraglide/messages/site_home_tab_routing.js";
import { site_home_tab_routing_link } from "$paraglide/messages/site_home_tab_routing_link.js";
import { site_home_tab_themes } from "$paraglide/messages/site_home_tab_themes.js";
import { site_home_tab_themes_link } from "$paraglide/messages/site_home_tab_themes_link.js";
import en from "../../../locales/en.yml?raw";
import zh from "../../../locales/zh-CN.yml?raw";
import formPage from "../../../src/features/pages/form_page.rs?raw";
import queries from "../../../src/features/pages/query_playground/queries/init.rs?raw";
import notificationSettings from "../../../src/features/pages/settings/notifications_section.rs?raw";
import route from "../../../src/shell/route.rs?raw";
import tokyoNight from "../../../themes/tokyonight.json?raw";

interface CodeTab {
  value: string;
  label: string;
  link: { label: string; href: string };
  files: { label: string; lang: CodeLanguage; code: string }[];
}

function excerpt(source: string, first: string, last: string): string {
  const found = source.indexOf(first);
  const end = source.indexOf(last, found);
  if (found < 0 || end < 0) throw new Error(`The app source no longer contains "${found < 0 ? first : last}".`);
  const lineEnd = source.indexOf("\n", end + last.length);
  const lines = source.slice(source.lastIndexOf("\n", found) + 1, lineEnd < 0 ? undefined : lineEnd).split("\n");
  const indent = lines[0]?.search(/\S/) ?? 0;
  return lines.map((line) => line.slice(indent)).join("\n");
}

const formText = (source: string) =>
  excerpt(source, "form_page_title:", source.match(/form_reset:.*/)?.[0] ?? "form_reset:");

export function codeTabs(go: (path: string) => string): CodeTab[] {
  return [
    {
      value: "routing",
      label: site_home_tab_routing(),
      link: { label: site_home_tab_routing_link(), href: go("/docs/routing/") },
      files: [
        {
          label: "src/shell/route.rs",
          lang: "rust",
          code: excerpt(route, "pub enum AppRoute {", "=> Page::Settings,\n        }\n    }"),
        },
      ],
    },
    {
      value: "themes",
      label: site_home_tab_themes(),
      link: { label: site_home_tab_themes_link(), href: go("/docs/themes/") },
      files: [{ label: "themes/tokyonight.json", lang: "json", code: tokyoNight.trimEnd() }],
    },
    {
      value: "i18n",
      label: site_home_tab_i18n(),
      link: { label: site_home_tab_i18n_link(), href: go("/docs/i18n/") },
      files: [
        { label: "locales/en.yml", lang: "yaml", code: formText(en) },
        { label: "locales/zh-CN.yml", lang: "yaml", code: formText(zh) },
      ],
    },
    {
      value: "forms",
      label: site_home_tab_forms(),
      link: { label: site_home_tab_forms_link(), href: go("/docs/forms/") },
      files: [
        {
          label: "src/features/pages/form_page.rs",
          lang: "rust",
          code: excerpt(formPage, "pub struct RegistrationForm {", "pub website: Option<String>,\n}"),
        },
      ],
    },
    {
      value: "query",
      label: site_home_tab_query(),
      link: { label: site_home_tab_query_link(), href: go("/docs/gpui-query/") },
      files: [
        {
          label: "src/features/pages/query_playground/queries/init.rs",
          lang: "rust",
          code: excerpt(queries, "pub(super) fn ensure_ttl_query", "\n    }"),
        },
      ],
    },
    {
      value: "notify",
      label: site_home_tab_notify(),
      link: { label: site_home_tab_notify_link(), href: go("/docs/notifications/") },
      files: [
        {
          label: "src/features/pages/settings/notifications_section.rs",
          lang: "rust",
          code: excerpt(
            notificationSettings,
            "notifications::send_from_window(",
            "cx,\n                            );",
          ),
        },
      ],
    },
  ];
}
