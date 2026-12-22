import { softwareApplication, softwareSourceCode, webSite } from "@hmziqrs/brand-core/structured-data";
import siteConfig, { repo } from "../site";
import { latestVersion } from "./release";

export const cloneCommand = `git clone ${repo}.git`;

export const appPages = [
  { value: "home", label: "Home" },
  { value: "form", label: "Form" },
  { value: "settings", label: "Settings" },
  { value: "notifications", label: "Notifications" },
  { value: "diagnostics", label: "Diagnostics" },
  { value: "query", label: "Query Playground" },
  { value: "error", label: "Error Playground" },
  { value: "about", label: "About" },
  { value: "sign-in", label: "Sign In" },
] as const;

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
