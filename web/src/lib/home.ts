import tokyoNight from "../samples/tokyonight.txt?raw";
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
    code: `// register once: sidebar, Cmd+K and deep links follow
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
    code: `let projects = use_query(
    QueryOptions::new("projects")
        .cache_policy(CachePolicy::Ttl { ttl_ms: 60_000 }),
    |signal| async move { api::projects().await },
    cx,
);`,
  },
  {
    value: "notify",
    label: "Notifications",
    link: { label: "Notifications docs", href: "/docs/notifications/" },
    file: "src/services/notifications/",
    lang: "rust" as const,
    code: `window.push_notification("Export finished", cx);

// native → toast → inbox, in that order`,
  },
];

export const comparison = {
  columns: ["Capability", "gpui-starter", "bare GPUI", "Tauri", "Electron"],
  rows: [
    ["Native GPU rendering", "✓", "✓", "webview", "webview"],
    ["Sidebar + page routing", "✓", "—", "—", "—"],
    ["Theme system, hot-reload", "24 built in", "—", "CSS", "CSS"],
    ["i18n", "✓ rust-i18n", "—", "plugin", "library"],
    ["Command launcher (Cmd+K)", "✓", "—", "—", "—"],
    ["Auto-updater (feature)", "✓", "—", "✓", "✓"],
    ["Keyring / secure storage", "✓", "—", "plugin", "plugin"],
    ["Crash reports + diagnostics", "✓", "—", "—", "✓"],
    ["Screen reader support", "✓ AccessKit", "manual", "✓", "✓"],
    ["Ships a browser engine", "no", "no", "system", "bundled"],
  ],
};

const featureList = [
  "24 built-in UI themes with hot-reload",
  "i18n with English and Simplified Chinese (rust-i18n)",
  "Form validation via gpui-form and koruma",
  "Cmd+K command palette launcher",
  "macOS system tray integration",
  "SQLite persistence with rusqlite",
  "Secure credential storage via OS keyring",
  "Ed25519-signed auto-update system with background checks",
  "gpui-query: TanStack Query-inspired async state management",
  "Undo and redo support",
  "Single-instance enforcement",
  "Desktop notifications",
  "Custom titlebar with drag regions",
  "Global keyboard shortcuts",
  "AccessKit accessibility",
  "Telemetry with opt-in consent gate",
  "Crash report generation and storage",
  "Diagnostics panel",
  "Multi-page navigation with sidebar",
  "WebSocket connectivity",
  "Error boundaries with recovery",
  "gpui-kit (gpui-component), gpui-form, gpui-query — pinned upstream crates, not vendored",
];

export const structuredData = [
  {
    "@context": "https://schema.org",
    "@type": "WebSite",
    name: "gpui-starter",
    url: siteConfig.url,
  },
  {
    "@context": "https://schema.org",
    "@type": "SoftwareApplication",
    name: "gpui-starter",
    url: siteConfig.url,
    description:
      "Ship Rust desktop apps faster. GPUI starter includes 24 themes, i18n (en + zh-CN), form validation, Cmd+K command palette, macOS tray, SQLite persistence, OS keyring storage, Ed25519-signed auto-update, gpui-query async state management, and AccessKit accessibility. MIT licensed.",
    applicationCategory: "DeveloperApplication",
    operatingSystem: "macOS",
    featureList,
    screenshot: new URL(siteConfig.og?.image?.src ?? "/og.png", siteConfig.url).href,
    softwareVersion: latestVersion,
    installUrl: `${repo}#installation`,
    downloadUrl: `${repo}/releases`,
    inLanguage: ["en", "zh-CN"],
    programmingLanguage: "Rust",
    keywords: [
      "GPUI",
      "Rust",
      "desktop app",
      "boilerplate",
      "SQLite",
      "auto-update",
      "i18n",
      "themes",
      "AccessKit",
      "command palette",
      "gpui-query",
      "async state management",
      "error boundaries",
      "WebSocket",
      "crash reporting",
    ],
    isAccessibleForFree: true,
    offers: {
      "@type": "Offer",
      price: "0",
      priceCurrency: "USD",
      availability: "https://schema.org/InStock",
    },
    author: {
      "@type": "Person",
      name: "hmziqrs",
      url: "https://hmziq.rs",
    },
    license: "https://opensource.org/licenses/MIT",
    codeRepository: repo,
    sameAs: repo,
  },
];
