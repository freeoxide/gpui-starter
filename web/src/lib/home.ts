import tokyoNight from "../samples/tokyonight.txt?raw";
import type { TerminalLineData } from "#brand/components/terminal-line.ts";
import siteConfig from "../site";
import { latestVersion } from "./release";

export const cloneCommand = "git clone https://github.com/freeoxide/gpui-starter.git";

const repo = "https://github.com/freeoxide/gpui-starter";

const runLines: TerminalLineData[] = [
  ["cmd", "cargo run"],
  ["note", `Compiling gpui-starter v${latestVersion}`],
  ["note", "Finished `dev` profile"],
  ["note", "Running `target/debug/gpui-starter`"],
  ["ok", "lifecycle       first_run = true"],
  ["ok", "single-instance lock acquired"],
  ["ok", "themes          24 loaded (embedded; dev watch)"],
  ["ok", "i18n            en, zh-CN"],
  ["ok", "sqlite          app support dir"],
  ["ok", "tray            skipped (platform-pack off)"],
  ["step", "window ready"],
];

const heroTestLines: TerminalLineData[] = [
  ["cmd", "cargo test"],
  ["ok", "test test_config_roundtrip .......... ok"],
  ["ok", "test test_config_default_serialization .. ok"],
  ["ok", "test test_update_status_serialization .. ok"],
  ["ok", "test test_theme_structure ............. ok"],
  ["ok", "test accessibility_checklist_exists ... ok"],
  ["ok", "test result: ok. 0 failed"],
];

const themeLines: TerminalLineData[] = [
  ["cmd", "cp themes/gruvbox.json themes/mine.json"],
  ["note", "watcher (dev)  themes/mine.json added"],
  ["ok", "theme reloaded  no restart · 25 themes"],
  ["cmd", "vim locales/zh-CN.yml"],
  ["note", "locales embedded at compile time"],
  ["ok", "restart to pick up locale changes"],
];

const workflowTestLines: TerminalLineData[] = [
  ["cmd", "cargo test"],
  ["ok", "minimal_v0_state_file_loads_and_migrates ........ ok"],
  ["ok", "migrated_legacy_config_leaves_update_checks_off . ok"],
  ["ok", "signature_verify_rejects_tampered_file_bytes .... ok"],
  ["ok", "signature_verify_rejects_short_signature ........ ok"],
  ["ok", "test result: ok. 0 failed"],
];

const bundleLines: TerminalLineData[] = [
  ["cmd", "bash scripts/macos-dev-app.sh"],
  ["note", "bundling   GPUI Starter.app"],
  ["note", "codesign   ad hoc"],
  ["ok", "target/debug/GPUI Starter.app"],
  ["cmd", 'open "$(bash scripts/macos-dev-app.sh)"'],
];

const shipLines: TerminalLineData[] = [
  ["cmd", "just dispatch-release 0.3.0"],
  ["note", "release    GitHub release v0.3.0"],
  ["note", "uploading  gh release v0.3.0"],
  ["note", "assets     3 platforms"],
  ["ok", "clients see the update on their next check"],
];

export const heroOutputs = [
  { value: "run", label: "cargo run", lines: runLines },
  { value: "test", label: "cargo test", lines: heroTestLines },
  { value: "reload", label: "hot reload", lines: themeLines },
];

export const workflow = [
  {
    label: "Install",
    cmd: "cargo run",
    desc: "Builds and launches the shell with all nine default pages wired. Install the pinned nightly toolchain first (see the README); no bundler to run.",
    lines: runLines,
  },
  {
    label: "Theme it",
    cmd: "cp themes/gruvbox.json themes/mine.json",
    desc: "In dev checkouts the watcher reloads themes in place, so the app keeps running. Shipped builds use the embedded theme set.",
    lines: themeLines,
  },
  {
    label: "Test",
    cmd: "cargo test",
    desc: "Integration harness under cfg(test), including updater signature rejection.",
    lines: workflowTestLines,
  },
  {
    label: "Bundle",
    cmd: "bash scripts/macos-dev-app.sh",
    desc: "Produces a codesigned .app you can open straight from the terminal.",
    lines: bundleLines,
  },
  {
    label: "Ship",
    cmd: "just dispatch-release 0.3.0",
    desc: "Cuts a GitHub release; clients see the available update on their next check.",
    lines: shipLines,
  },
];

export const builtOn = [
  "Rust",
  "GPUI",
  "gpui-query",
  "gpui-form",
  "SQLite",
  "rust-i18n",
  "AccessKit",
  "ed25519",
  "keyring",
  "tokio",
];

export const subsystems = [
  {
    title: "App shell",
    sub: "replaces hand-rolled chrome",
    body: "Custom title bar with drag regions and traffic lights, collapsible sidebar, status bar, route-based pages.",
    code: "impl Render for Page",
    href: "/docs/architecture/",
  },
  {
    title: "Persistence",
    sub: "replaces sqlite glue · dirs · keyring",
    body: "rusqlite storage, versioned JSON config with a migration chain, OS keyring for secrets.",
    code: "migrate(config)",
    href: "/docs/secure-storage/",
  },
  {
    title: "OS integration",
    sub: "replaces tauri plugins",
    body: "Tray menu, native notifications with toast fallback, global hotkey, deep links through the instance guard.",
    code: "gpui-starter://home",
    href: "/docs/notifications/",
  },
  {
    title: "gpui-query",
    sub: "replaces bespoke async state",
    body: "TanStack-style caching for entities: stale-while-revalidate, retries, invalidation, infinite queries.",
    code: 'use_query("projects")',
    href: "/docs/gpui-query/",
  },
];

export const pages = [
  { n: "01", title: "Home", body: "Landing page for the shell, with first-run, locale and notification shortcuts." },
  {
    n: "02",
    title: "Form",
    body: "gpui-form inputs bound to a struct, koruma validation rules, errors localized through rust-i18n.",
  },
  {
    n: "03",
    title: "Settings",
    body: "Theme switcher, locale picker and telemetry consent gate, all persisted to versioned JSON config.",
  },
  { n: "04", title: "About", body: "Version and app info, localized with the rest of the shell." },
  {
    n: "05",
    title: "Diagnostics",
    body: "Live subsystem health, active entities, theme metadata, and debug actions for support.",
  },
  {
    n: "06",
    title: "Notifications",
    body: "Native OS notifications with in-app toast fallback and a persistent inbox the user can reopen.",
  },
  {
    n: "07",
    title: "Query Playground",
    body: "gpui-query data fetching wired into a page you can inspect and break on purpose.",
  },
  {
    n: "08",
    title: "Error Playground",
    body: "The error boundary test page: panics on demand so recovery is something you can rehearse.",
  },
  {
    n: "09",
    title: "Sign In",
    body: "Authentication surface delegating to the vendored auth crate when its feature is on.",
  },
];

export const stats = [
  { value: "24", label: "themes", detail: "embedded; dev hot-reload" },
  { value: "9", label: "pages wired" },
  { value: "2", label: "locales", detail: "en, zh-CN" },
  { value: "0", label: "webviews shipped" },
];

export const themeNames = [
  "Adventure",
  "Alduin",
  "Asciinema",
  "Ayu",
  "Catppuccin",
  "Crush",
  "Everforest",
  "Fahrenheit",
  "Flexoki",
  "Gruvbox",
  "Harper",
  "High Contrast Dark",
  "High Contrast Light",
  "Hybrid",
  "Jellybeans",
  "Kibble",
  "macOS Classic",
  "Matrix",
  "Mellifluous",
  "Molokai",
  "Solarized",
  "Spaceduck",
  "Tokyo Night",
  "Twilight",
];

export const apiTabs = [
  {
    value: "routing",
    label: "Routing",
    title: "Page routing",
    body: "A page is an entity plus a route entry. Sidebar, Cmd+K launcher and deep links all read the same registry.",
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
    title: "Theme system",
    body: "24 themes ship as plain JSON in themes/. In dev checkouts the watcher picks up a new file while the app runs; shipped builds use the embedded set.",
    link: { label: "Theme guide", href: "/docs/themes/" },
    file: "themes/tokyonight.json",
    lang: "json" as const,
    code: tokyoNight.trimEnd(),
  },
  {
    value: "i18n",
    label: "i18n",
    title: "rust-i18n",
    body: "Built on rust-i18n with YAML locale files, so message keys resolve at runtime. Validation errors resolve through the same localize path.",
    link: { label: "i18n setup", href: "/docs/i18n/" },
    file: "locales/en.yml",
    lang: "text" as const,
    code: `about_version: "Version %{version}"

// src/features/pages/form_page.rs
label.child(crate::i18n::localize("form_submit"))`,
  },
  {
    value: "forms",
    label: "Forms",
    title: "Forms & validation",
    body: "gpui-form binds inputs to a struct; koruma derives the rules. Messages come back localized, per field.",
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
    title: "gpui-query",
    body: "Cache policy per query, plus retries, invalidation and cancellation, all observable from an entity.",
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
    title: "Notifications",
    body: "It uses the native OS backend where one exists and falls back to an in-app toast where it doesn't. Either way the message lands in an inbox the user can reopen.",
    link: { label: "Notifications docs", href: "/docs/notifications/" },
    file: "src/services/notifications/",
    lang: "rust" as const,
    code: `window.push_notification("Export finished", cx);

// native → toast → inbox, in that order`,
  },
];

export const wiring = [
  {
    title: "Command launcher",
    path: "features/command_palette.rs",
    body: "Cmd+K opens a floating palette with fuzzy search across every registered action. Full keyboard navigation.",
  },
  {
    title: "Undo / redo",
    path: "services/undo_stack.rs",
    body: "Command-pattern stack behind the Edit menu. Record reversible actions in one call, works across any operation.",
  },
  {
    title: "Crash reporting",
    path: "services/crash_report.rs",
    body: "Panic hooks capture stack traces and write structured reports to disk. Surface or upload them on next launch.",
  },
  {
    title: "Telemetry",
    path: "services/telemetry/",
    body: "Three modes (disabled, local-only, remote) behind an explicit consent gate. You decide what leaves the machine.",
  },
  {
    title: "Logging",
    path: "services/logging.rs",
    body: "File-based logging through tracing-appender, with env-filter levels wired to the same config.",
  },
  {
    title: "Accessibility",
    path: "services/accessibility.rs",
    body: "AccessKit integration so the tree is exposed to VoiceOver, Narrator and Orca.",
  },
  {
    title: "Secure storage",
    path: "services/secure_storage.rs",
    body: "OS keyring for secrets: macOS Keychain, Windows Credential Manager, Linux kernel keyutils.",
  },
  {
    title: "Deep links",
    path: "platform/ipc/",
    body: "URL-scheme handling forwarded through the single-instance guard, so a link reaches the running window.",
  },
  {
    title: "Lifecycle",
    path: "services/first_run.rs",
    body: "Startup, shutdown and crash state machine, including first-run detection for onboarding.",
  },
  {
    title: "Connectivity",
    path: "services/connectivity.rs",
    body: "Online/offline awareness so async work can back off instead of piling up retries.",
  },
  {
    title: "Background tasks",
    path: "services/tasks.rs",
    body: "A task registry over the tokio runtime, cancelled cleanly on shutdown.",
  },
  {
    title: "Error surface",
    path: "services/error_surface.rs",
    body: "One place errors are collected and rendered, instead of unwrap() scattered through the UI.",
  },
];

export const comparison = {
  columns: ["Capability", "gpui-starter", "bare GPUI", "Tauri", "Electron"],
  rows: [
    ["Native GPU rendering", "✓", "✓", "webview", "webview"],
    ["Sidebar + page routing", "✓", "—", "—", "—"],
    ["Theme system, hot-reload", "24 built in", "—", "CSS", "CSS"],
    ["i18n with typed keys", "✓ rust-i18n", "—", "plugin", "library"],
    ["Command launcher (Cmd+K)", "✓", "—", "—", "—"],
    ["Auto-updater (feature)", "✓", "—", "✓", "✓"],
    ["Keyring / secure storage", "✓", "—", "plugin", "plugin"],
    ["Crash reports + diagnostics", "✓", "—", "—", "✓"],
    ["Screen reader support", "✓ AccessKit", "manual", "✓", "✓"],
    ["Ships a browser engine", "no", "no", "system", "bundled"],
  ],
};

export const docsCards = [
  {
    title: "Docs",
    body: "Lifecycle, entities, themes, i18n, tray, updater. What each subsystem is and how to configure it.",
    items: ["Getting started", "Architecture", "Routing"],
    link: { label: "Read the docs", href: "/docs/getting-started/" },
  },
  {
    title: "Blog",
    body: "Procedural walkthroughs and framework comparisons. Title, context, code, command, done.",
    items: ["Build a custom title bar", "keyring for credentials", "CI/CD for desktop builds"],
    link: { label: "Browse articles", href: "/blog/" },
  },
  {
    title: "FAQ",
    body: "The questions that come up before the first build. One answer each, no preamble.",
    items: ["What is GPUI?", "Supported platforms", "Adding themes"],
    prefix: "Q",
    link: { label: "Browse questions", href: "/faq/" },
  },
];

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
