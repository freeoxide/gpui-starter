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
    sub: "the version that has to compile",
    body: "Proper error handling, entity lifecycle management, render purity. The kind of code you write when the app has to work.",
  },
  {
    title: "Everything ships",
    sub: "working on first run",
    body: "Themes, i18n, forms, launcher. All working the first time you run cargo run (tray icon arrives with the platform-pack feature).",
  },
  {
    title: "Battle-tested structure",
    sub: "from production apps",
    body: "State tiers, render purity, backpressure handling. Patterns used in production GPUI apps, not ones that looked good in a blog post.",
  },
  {
    title: "Open source",
    sub: "MIT licensed",
    body: "Fork it, change it, ship it. No attribution required, no strings attached.",
  },
];

export const mechanics: readonly Mechanic[] = [
  {
    title: "AppRoot owns the layout",
    body: "A resizable sidebar next to a content area. Pages are enum variants; the active one gets rendered.",
  },
  {
    title: "Sidebar drives navigation",
    body: "Click a nav item to switch pages. The content area re-renders with the new view. No router, just an enum match.",
  },
  {
    title: "Cmd+K launcher",
    body: "A floating popup with fuzzy search. Selections write back through a global, so any part of the app can respond.",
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
    title: "The updater checks for new versions",
    body: "Update checks against a signed manifest (updater feature). Applying an update consumes a pre-signed swap marker placed by your release pipeline.",
  },
];

export const facts: readonly Fact[] = [
  { value: `v${latestVersion}`, label: "current version" },
  { value: "24", label: "built-in themes" },
  { value: "9", label: "pages wired" },
  { value: "MIT", label: "license" },
  { value: "2024", label: "rust edition" },
];
