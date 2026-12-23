import type { AboutPageData } from "@hmziqrs/brand-core/about-page";

export const about: AboutPageData = {
  title: "Copy it. Ship it. Make it yours.",
  accent: "Make it yours.",
  paragraphs: [
    "GPUI is Zed's GPU-accelerated UI framework for Rust. It draws the interface, and leaves navigation, settings, storage and packaging to each app.",
    "gpui-starter is a working multi-page desktop app that fills that gap. Clone all of it, or generate a project with only the modules you want.",
  ],
  groups: [
    {
      id: "rules",
      heading: "Three rules the repo keeps",
      cols: 3,
      items: [
        {
          icon: "code",
          title: "Real Rust code",
          body: "The template is the app. CI compiles and tests the same code you clone, on macOS, Linux and Windows.",
        },
        {
          icon: "rocket",
          title: "Runs on first build",
          body: "Themes, i18n, forms, notifications and the launcher work in the default build. The tray icon needs the platform-pack feature.",
        },
        {
          icon: "layers",
          title: "Layers with a test",
          body: "Each layer imports only from the layers below it. tests/architecture.rs fails when a change breaks that order.",
        },
      ],
    },
    {
      id: "how",
      heading: "How it works",
      cols: 3,
      items: [
        {
          title: "Layout",
          body: "A resizable sidebar sits next to a content area. Pages are enum variants, and the active one gets rendered.",
          links: [{ label: "Architecture guide", href: "/docs/architecture/" }],
        },
        {
          title: "Navigation",
          body: "Click a sidebar item to open its page. Deep links such as gpui-starter://settings open the same pages.",
          links: [{ label: "Routing guide", href: "/docs/routing/" }],
        },
        {
          title: "Launcher",
          body: "Cmd+K on macOS, or Ctrl+K on Linux and Windows, opens a searchable list of pages and commands.",
          links: [{ label: "Launcher guide", href: "/docs/command-launcher/" }],
        },
        {
          title: "Themes",
          body: "In a dev checkout, save a theme's JSON file and the running app picks up the change. Shipped builds use the embedded set.",
          links: [{ label: "Theme guide", href: "/docs/themes/" }],
        },
        {
          title: "Async data",
          body: "gpui-query fetches from APIs, caches results and refetches on a timer, much like TanStack Query.",
          links: [{ label: "gpui-query guide", href: "/docs/gpui-query/" }],
        },
        {
          title: "Updates",
          body: "The opt-in updater checks a release manifest. It installs a build your pipeline has staged only when the Ed25519 signature is valid.",
          links: [{ label: "Updater guide", href: "/docs/auto-updater/" }],
        },
      ],
    },
  ],
};
