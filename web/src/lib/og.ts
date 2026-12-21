import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { color, readTheme, svgPaint } from "@hmziqrs/brand-core/color";
import paletteCss from "@hmziqrs/brand-core/palette.css?raw";
import type { SiteEntry } from "@hmziqrs/brand-core/site-index";
import type { Ctx } from "@hmziqrs/brand-core/social/parts";
import { settings, sizes } from "@hmziqrs/brand-core/social/settings";
import { signedCard, signedSite } from "@hmziqrs/brand-core/social/signed";
import systemCss from "@hmziqrs/brand-core/system.css?raw";
import { Resvg } from "@resvg/resvg-js";
import site from "../site";

const require = createRequire(import.meta.url);
const fonts = dirname(require.resolve("@hmziqrs/brand-core/assets/fonts/onest-latin-400-normal.ttf"));

const ctx: Ctx = { Resvg, fontFiles: settings.fonts.map((file) => join(fonts, file)), color, svgPaint };
const theme = readTheme(`${paletteCss}\n${systemCss}`).dark;
const signed = signedSite({ url: site.url, name: site.name, maker: site.maker }, "Gs");

export function siteCard(): Uint8Array<ArrayBuffer> {
  const card = signedCard(ctx, theme, {
    ...sizes.og,
    site: signed,
    title: "One repo for the whole desktop app.",
    accent: true,
    lede: "A Rust boilerplate for GPUI",
    rings: site.name,
  });
  return new Uint8Array(card);
}

export function pageCard(entry: SiteEntry): Uint8Array<ArrayBuffer> {
  const post =
    entry.kind === "blog" && entry.date ? { date: new Date(entry.date).toISOString() } : { path: entry.path };
  return new Uint8Array(
    signedCard(ctx, theme, { ...sizes.og, site: signed, title: entry.title, ...post, rings: entry.title }),
  );
}
