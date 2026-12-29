import { jsonLdGraph, softwareApplication, softwareSourceCode, webSite } from "@hmziqrs/brand-core/structured-data";
import { site_home_compare_col_capability } from "$paraglide/messages/site_home_compare_col_capability.js";
import { site_home_compare_row_a11y } from "$paraglide/messages/site_home_compare_row_a11y.js";
import { site_home_compare_row_browser } from "$paraglide/messages/site_home_compare_row_browser.js";
import { site_home_compare_row_diagnostics } from "$paraglide/messages/site_home_compare_row_diagnostics.js";
import { site_home_compare_row_gpu } from "$paraglide/messages/site_home_compare_row_gpu.js";
import { site_home_compare_row_i18n } from "$paraglide/messages/site_home_compare_row_i18n.js";
import { site_home_compare_row_keyring } from "$paraglide/messages/site_home_compare_row_keyring.js";
import { site_home_compare_row_launcher } from "$paraglide/messages/site_home_compare_row_launcher.js";
import { site_home_compare_row_routing } from "$paraglide/messages/site_home_compare_row_routing.js";
import { site_home_compare_row_themes } from "$paraglide/messages/site_home_compare_row_themes.js";
import { site_home_compare_row_updates } from "$paraglide/messages/site_home_compare_row_updates.js";
import { site_home_compare_val_bundled } from "$paraglide/messages/site_home_compare_val_bundled.js";
import { site_home_compare_val_library } from "$paraglide/messages/site_home_compare_val_library.js";
import { site_home_compare_val_manual } from "$paraglide/messages/site_home_compare_val_manual.js";
import { site_home_compare_val_no } from "$paraglide/messages/site_home_compare_val_no.js";
import { site_home_compare_val_plugin } from "$paraglide/messages/site_home_compare_val_plugin.js";
import { site_home_compare_val_signed_updates } from "$paraglide/messages/site_home_compare_val_signed_updates.js";
import { site_home_compare_val_system } from "$paraglide/messages/site_home_compare_val_system.js";
import { site_home_compare_val_themes_count } from "$paraglide/messages/site_home_compare_val_themes_count.js";
import { site_home_compare_val_webview } from "$paraglide/messages/site_home_compare_val_webview.js";
import { site_home_meta_description } from "$paraglide/messages/site_home_meta_description.js";
import siteConfig, { repo } from "#src/site";
import { latestVersion } from "#src/lib/release";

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

export function comparisonTable() {
  return {
    columns: [site_home_compare_col_capability(), "gpui-starter", "bare GPUI", "Tauri", "Electron"],
    rows: [
      [site_home_compare_row_gpu(), "✓", "✓", site_home_compare_val_webview(), site_home_compare_val_webview()],
      [site_home_compare_row_routing(), "✓", "—", "—", "—"],
      [site_home_compare_row_themes(), site_home_compare_val_themes_count(), "—", "CSS", "CSS"],
      [
        site_home_compare_row_i18n(),
        "✓ rust-i18n",
        "—",
        site_home_compare_val_plugin(),
        site_home_compare_val_library(),
      ],
      [site_home_compare_row_launcher(), "✓", "—", "—", "—"],
      [
        site_home_compare_row_updates(),
        site_home_compare_val_signed_updates(),
        "—",
        site_home_compare_val_plugin(),
        "✓ autoUpdater",
      ],
      [site_home_compare_row_keyring(), "✓ keyring", "—", site_home_compare_val_plugin(), "✓ safeStorage"],
      [site_home_compare_row_diagnostics(), "✓", "—", "—", "✓"],
      [site_home_compare_row_a11y(), "✓ AccessKit", site_home_compare_val_manual(), "✓", "✓"],
      [
        site_home_compare_row_browser(),
        site_home_compare_val_no(),
        site_home_compare_val_no(),
        site_home_compare_val_system(),
        site_home_compare_val_bundled(),
      ],
    ],
  };
}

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

export function homeStructuredData(locale: string) {
  const description = site_home_meta_description();
  return jsonLdGraph([
    webSite({ name: siteConfig.name, url: siteConfig.url, description, inLanguage: locale }),
    {
      ...softwareApplication({
        name: siteConfig.name,
        url: siteConfig.url,
        description,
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
      description,
      author,
    }),
  ]);
}
