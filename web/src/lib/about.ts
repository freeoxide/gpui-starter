import { latestVersion } from "./release";

interface Principle {
  title: string;
  sub: string;
  body: string;
}

interface Mechanic {
  title: string;
  body: string;
}

interface Fact {
  value: string;
  label: string;
}

export const principles: readonly Principle[] = [
  {
    title: "Real Rust code",
    sub: "no mock-ups",
    body: "The template is the app. CI compiles and tests the same code you clone, on macOS, Linux and Windows.",
  },
  {
    title: "Runs on first build",
    sub: "cargo run",
    body: "Themes, i18n, forms, notifications and the launcher work in the default build. The tray icon needs the platform-pack feature.",
  },
  {
    title: "Layers with a test",
    sub: "tests/architecture.rs",
    body: "Each layer imports only from the layers below it. A test fails when a change breaks that order.",
  },
  {
    title: "Open source",
    sub: "MIT licensed",
    body: "Fork it, change it, ship it. Keep the copyright and license notice in copies of the code.",
  },
];

export const mechanics: readonly Mechanic[] = [
  {
    title: "AppRoot owns the layout",
    body: "A resizable sidebar next to a content area. Pages are enum variants; the active one gets rendered.",
  },
  {
    title: "Sidebar drives navigation",
    body: "Click an item and the content area renders that page. Deep links such as gpui-starter://settings open the same pages.",
  },
  {
    title: "One launcher for pages and commands",
    body: "Cmd+K on macOS, or Ctrl+K on Linux and Windows, opens a searchable list of pages and commands.",
  },
  {
    title: "Themes reload from disk",
    body: "In dev checkouts ThemeRegistry watches the themes/ directory: edit a JSON file, save it, and the running app picks up the change immediately. Shipped builds use the embedded set.",
  },
  {
    title: "gpui-query handles async data",
    body: "Fetch from APIs, cache results, refetch on a timer. The same pattern as TanStack Query, built for GPUI entities.",
  },
  {
    title: "Updates are verified before they install",
    body: "With the updater feature, the app can check a release manifest. It swaps in a staged build only when the Ed25519 signature is valid. Your release pipeline stages the build.",
  },
];

export const facts: readonly Fact[] = [
  { value: `v${latestVersion}`, label: "latest release" },
  { value: "24", label: "built-in themes" },
  { value: "9", label: "pages wired" },
  { value: "MIT", label: "license" },
  { value: "2024", label: "rust edition" },
];
