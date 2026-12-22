import tokyoNight from "../samples/tokyonight.txt?raw";
import { softwareApplication, softwareSourceCode, webSite } from "@hmziqrs/brand-core/structured-data";
import type { TerminalLineData } from "#brand/components/terminal-line.ts";
import siteConfig from "../site";
import { latestVersion } from "./release";

export const cloneCommand = "git clone https://github.com/freeoxide/gpui-starter.git";

const repo = "https://github.com/freeoxide/gpui-starter";

export const generatorLines: TerminalLineData[] = [
  ["cmd", "create-gpui-starter add music canvas"],
  ["note", "action add"],
  ["note", "added canvas,music"],
  ["note", "resolved about,canvas,core,error-playground,home,music,settings"],
  ["note", "files_written 29"],
  ["note", "files_deleted 0"],
  ["note", "next cargo run"],
  ["cmd", "cargo run"],
];

export const appPages = {
  en: {
    home: "Home",
    form: "Form",
    settings: "Settings",
    notifications: "Notifications",
    diagnostics: "Diagnostics",
    query: "Query Playground",
    error: "Error Playground",
    about: "About",
    signIn: "Sign In",
  },
  zh: {
    home: "首页",
    form: "表单",
    settings: "设置",
    notifications: "通知",
    diagnostics: "诊断",
    query: "查询演练场",
    error: "错误演练场",
    about: "关于",
    signIn: "登录",
  },
} as const;

export type AppPage = keyof (typeof appPages)["en"];

export const apiTabs = [
  {
    value: "routing",
    label: "Routing",
    link: { label: "Routing docs", href: "/docs/routing/" },
    file: "src/shell/page.rs",
    lang: "rust" as const,
    code: `// register once: sidebar, launcher and deep links follow
pub const fn host(self) -> &'static str {
    match self {
        Page::Home => "home",
        Page::Form => "form",
        // ... one arm per variant; Page::all() drives sidebar + deep links
    }
}`,
  },
  {
    value: "themes",
    label: "Themes",
    link: { label: "Theme guide", href: "/docs/themes/" },
    file: "themes/tokyonight.json",
    lang: "json" as const,
    code: tokyoNight.trimEnd(),
  },
  {
    value: "i18n",
    label: "i18n",
    link: { label: "i18n setup", href: "/docs/i18n/" },
  },
  {
    value: "forms",
    label: "Forms",
    link: { label: "Forms guide", href: "/docs/forms/" },
    file: "src/features/pages/form_page.rs",
    lang: "rust" as const,
    code: `#[derive(GpuiForm, Koruma)]
struct RegistrationForm {
    email: String,
    password: String,
    website: Option<String>,
}`,
  },
  {
    value: "query",
    label: "Query",
    link: { label: "gpui-query docs", href: "/docs/gpui-query/" },
    file: "src/features/pages/query_playground/queries/init.rs",
    lang: "rust" as const,
    code: `let (projects, _subscription) = use_query(
    QueryOptions::new("projects")
        .cache_policy(CachePolicy::Ttl { ttl_ms: 60_000 }),
    |_signal| async move { api::projects().await },
    cx,
);`,
  },
  {
    value: "notify",
    label: "Notifications",
    link: { label: "Notifications docs", href: "/docs/notifications/" },
    file: "src/services/notifications/",
    lang: "rust" as const,
    code: `notifications::send_from_window(
    NotificationRequest::foreground("Export", "Export finished"),
    window,
    cx,
);

// OS notification first, in-app toast if that fails,
// and every attempt is kept in the inbox`,
  },
];

export const comparison = {
  columns: ["Capability", "gpui-starter", "bare GPUI", "Tauri", "Electron"],
  rows: [
    ["Native GPU rendering", "✓", "✓", "webview", "webview"],
    ["Sidebar + page routing", "✓", "—", "—", "—"],
    ["Theme system, hot-reload", "24 built in", "—", "CSS", "CSS"],
    ["i18n", "✓ rust-i18n", "—", "plugin", "library"],
    ["Command launcher", "✓", "—", "—", "—"],
    ["Updates", "signed checks, opt-in", "—", "plugin", "✓ autoUpdater"],
    ["OS-backed secret storage", "✓ keyring", "—", "plugin", "✓ safeStorage"],
    ["Crash reports + diagnostics", "✓", "—", "—", "✓"],
    ["Screen reader support", "✓ AccessKit", "manual", "✓", "✓"],
    ["Ships a browser engine", "no", "no", "system", "bundled"],
  ],
};

const featureList = [
  "24 built-in themes",
  "English and Simplified Chinese interface (rust-i18n)",
  "Form validation with gpui-form and koruma",
  "Command launcher: Cmd+K on macOS, Ctrl+K on Linux and Windows",
  "SQLite storage with rusqlite",
  "Credential storage in the OS keyring",
  "Async queries and caching with gpui-query",
  "Desktop notifications with an in-app inbox",
  "Diagnostics page and local crash reports",
  "Single-instance guard and deep links",
  "Screen reader support through AccessKit",
  "Opt-in system tray on macOS and Windows",
  "Opt-in update checks with Ed25519-verified installs",
  "Project generator with selectable modules",
];

const author = { name: "hmziqrs", url: "https://hmziq.rs" };

export const structuredData = [
  webSite({ name: siteConfig.name, url: siteConfig.url, description: siteConfig.description, inLanguage: "en" }),
  {
    ...softwareApplication({
      name: siteConfig.name,
      url: siteConfig.url,
      description: siteConfig.description,
      applicationCategory: "DeveloperApplication",
      operatingSystem: "macOS, Linux, Windows",
      offers: { price: "0", priceCurrency: "USD" },
      downloadUrl: new URL("/download/", siteConfig.url).href,
      softwareVersion: latestVersion,
      author,
      image: new URL(siteConfig.og?.image?.src ?? "/og.png", siteConfig.url).href,
    }),
    featureList,
    license: "https://opensource.org/licenses/MIT",
    sameAs: repo,
  },
  softwareSourceCode({
    name: siteConfig.name,
    url: siteConfig.url,
    codeRepository: repo,
    programmingLanguage: "Rust",
    description: siteConfig.description,
    author,
  }),
];
