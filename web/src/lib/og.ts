import { createRequire } from "node:module";
import { color, readTheme, svgPaint } from "@hmziqrs/brand-core/color";
import { ogCardFor, renderOgPng, type OgCtx, type OgEntryLike } from "@hmziqrs/brand-core/og";
import paletteCss from "@hmziqrs/brand-core/palette.css?raw";
import { settings } from "@hmziqrs/brand-core/social/settings";
import systemCss from "@hmziqrs/brand-core/system.css?raw";
import { Resvg } from "@resvg/resvg-js";
import site from "#src/site";

const require = createRequire(import.meta.url);
const ctx: OgCtx = {
  Resvg,
  fontFiles: settings.fonts.map((name) => require.resolve(`@hmziqrs/brand-core/assets/fonts/${name}`)),
  color,
  svgPaint,
};
const theme = readTheme(`${paletteCss}\n${systemCss}`).dark;

export function ogCard(entry: OgEntryLike, accent = false): Response {
  const png = renderOgPng(ctx, theme, site, { ...ogCardFor(entry, site), accent });
  return new Response(new Uint8Array(png), { headers: { "content-type": "image/png" } });
}
