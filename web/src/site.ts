import { hmziq, hmziqSites } from "@hmziqrs/brand-core/presets/hmziq";
import { defineSite } from "@hmziqrs/brand-core/site";

export const repo = "https://github.com/freeoxide/gpui-starter";
export const installCli = "cargo install gpui-starter --locked";

export default defineSite({
  id: "gpui-starter",
  preset: hmziq,
  family: {
    title: "More from hmziq",
    sites: [
      ...hmziqSites.filter(({ id }) => id !== "gpui-form"),
      {
        id: "nutter-tools",
        name: "Nutter Tools",
        symbol: "Nt",
        href: "https://nutter.tools",
        note: "Browser tools",
        material: null,
      },
    ],
  },
  url: "https://gpui-starter.freeoxide.com",
  trailingSlash: "always",
  lang: "en",
  name: "gpui-starter",
  wordmark: "gpui-starter",
  copyright: { holder: "freeoxide", href: "https://freeoxide.com" },
  tagline:
    "A GPUI desktop app template. Routing, themes, i18n, SQLite and keyring storage are wired up. The tray and update checks are opt-in. MIT licensed.",
  description:
    "A Rust desktop app template for GPUI: 24 themes, i18n, forms, a command launcher, SQLite and OS keyring storage. Pick the modules you need. MIT licensed.",
  nav: [
    { label: "Docs", href: "/docs/" },
    { label: "CLI", href: "/docs/cli/" },
    { label: "Blog", href: "/blog/" },
    { label: "FAQ", href: "/faq/" },
    { label: "Changelog", href: "/changelog/" },
    { label: "About", href: "/about/" },
  ],
  cta: { label: "Download", href: "/download/" },
  github: repo,
  footer: {
    command: installCli,
    columns: [
      {
        title: "Documentation",
        links: [
          { label: "Get started", href: "/docs/getting-started/" },
          { label: "CLI", href: "/docs/cli/" },
          { label: "Download", href: "/download/" },
          { label: "Themes", href: "/docs/themes/" },
          { label: "i18n", href: "/docs/i18n/" },
          { label: "Forms", href: "/docs/forms/" },
          { label: "Changelog", href: "/changelog/" },
          { label: "Architecture", href: "/docs/architecture/" },
          { label: "Performance", href: "/docs/performance/" },
          { label: "FAQ", href: "/faq/" },
          { label: "Blog", href: "/blog/" },
        ],
      },
      {
        title: "Community",
        links: [
          { label: "About", href: "/about/" },
          { label: "GitHub", href: repo },
          { label: "Issues", href: `${repo}/issues` },
          { label: "hmziq.rs", href: "https://hmziq.rs" },
        ],
      },
      {
        title: "Legal",
        links: [
          { label: "Privacy policy", href: "/privacy/" },
          { label: "Terms of use", href: "/terms/" },
          { label: "MIT license", href: `${repo}/blob/master/LICENSE` },
        ],
      },
    ],
  },
  socials: [
    { platform: "github", href: repo },
    { platform: "x", href: "https://x.com/hmziqrs", handle: "hmziqrs" },
  ],
  author: {
    name: "hmziqrs",
    symbol: "Hq",
    href: "https://hmziq.rs",
    socials: [
      { platform: "github", href: "https://github.com/hmziqrs" },
      { platform: "x", href: "https://x.com/hmziqrs", handle: "hmziqrs" },
      { platform: "linkedin", href: "https://www.linkedin.com/in/hmziqrs" },
      { platform: "reddit", href: "https://www.reddit.com/user/hmziq_rs" },
    ],
  },
  firebase: {
    apiKey: "AIzaSyDI-CutFk3prIj64gQfz332Cnrvh3xeUfc",
    authDomain: "gpui-starter.firebaseapp.com",
    projectId: "gpui-starter",
    storageBucket: "gpui-starter.firebasestorage.app",
    messagingSenderId: "117315648896",
    appId: "1:117315648896:web:4291ed5b219b49d7cfd565",
    measurementId: "G-9KJX86QRFG",
  },
  feeds: { rss: "/feed.xml", atom: "/feed.atom", title: "gpui-starter Blog" },
  sitemap: "/sitemap-index.xml",
  og: {
    image: { src: "/og.png", width: 1200, height: 630, alt: "gpui-starter: a GPUI template for Rust desktop apps" },
  },
  icons: { dir: "./icons" },
});
