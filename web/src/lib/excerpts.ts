import type { CodeLanguage } from "@hmziqrs/brand-core/data";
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

export const codeTabs: CodeTab[] = [
  {
    value: "routing",
    label: "Routing",
    link: { label: "Routing docs", href: "/docs/routing/" },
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
    label: "Themes",
    link: { label: "Theme guide", href: "/docs/themes/" },
    files: [{ label: "themes/tokyonight.json", lang: "json", code: excerpt(tokyoNight, "{", '"foreground":') }],
  },
  {
    value: "i18n",
    label: "i18n",
    link: { label: "i18n setup", href: "/docs/i18n/" },
    files: [
      { label: "locales/en.yml", lang: "yaml", code: formText(en) },
      { label: "locales/zh-CN.yml", lang: "yaml", code: formText(zh) },
    ],
  },
  {
    value: "forms",
    label: "Forms",
    link: { label: "Forms guide", href: "/docs/forms/" },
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
    label: "Query",
    link: { label: "gpui-query docs", href: "/docs/gpui-query/" },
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
    label: "Notifications",
    link: { label: "Notifications docs", href: "/docs/notifications/" },
    files: [
      {
        label: "src/features/pages/settings/notifications_section.rs",
        lang: "rust",
        code: excerpt(notificationSettings, "notifications::send_from_window(", "cx,\n                            );"),
      },
    ],
  },
];
