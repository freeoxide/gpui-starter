import type { AboutPageData } from "@hmziqrs/brand-core/about-page";
import { latestVersion } from "./release";

export const about: AboutPageData = {
  title: "Copy it. Ship it. Make it yours.",
  accent: "Make it yours.",
  paragraphs: [
    "GPUI is Zed's GPU-accelerated UI framework for Rust. It draws the interface, and leaves navigation, settings, storage and packaging to each app.",
    "gpui-starter is a working multi-page desktop app that fills that gap. It started as a personal reference. Other people found it useful, so I cleaned it up and released it. Clone all of it, or generate a project with only the modules you want.",
  ],
  principlesHeading: "Four rules the repo keeps",
  principles: [
    {
      title: "Real Rust code",
      body: "The template is the app. CI compiles and tests the same code you clone, on macOS, Linux and Windows.",
    },
    {
      title: "Runs on first build",
      body: "Themes, i18n, forms, notifications and the launcher work in the default build. The tray icon needs the platform-pack feature.",
    },
    {
      title: "Layers with a test",
      body: "Each layer imports only from the layers below it. tests/architecture.rs fails when a change breaks that order.",
    },
    {
      title: "MIT licensed",
      body: "Fork it, change it, ship it. Keep the copyright and license notice in copies of the code.",
    },
  ],
  closing: [
    ["h", "How it works"],
    [
      "ul",
      [
        "**Layout:** AppRoot puts a resizable sidebar next to a content area. Pages are enum variants, and the active one gets rendered.",
        "**Navigation:** Click a sidebar item and the content area renders that page. Deep links such as gpui-starter://settings open the same pages.",
        "**Launcher:** Cmd+K on macOS, or Ctrl+K on Linux and Windows, opens a searchable list of pages and commands.",
        "**Themes:** In dev checkouts ThemeRegistry watches the themes/ directory. Save a JSON file and the running app picks up the change. Shipped builds use the embedded set.",
        "**Async data:** gpui-query fetches from APIs, caches results and refetches on a timer. The same pattern as TanStack Query, built for GPUI entities.",
        "**Updates:** With the updater feature, the app can check a release manifest. It swaps in a staged build only when the Ed25519 signature is valid. Your release pipeline stages the build.",
      ],
    ],
    ["h", "At a glance"],
    [
      "defs",
      [
        ["Latest release", `v${latestVersion}`],
        ["Built-in themes", "24"],
        ["Pages wired", "9"],
        ["Rust edition", "2024"],
      ],
    ],
  ],
  cta: { title: "Clone it and start deleting.", href: "/docs/getting-started/", label: "Get started" },
};
