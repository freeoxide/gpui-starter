import settings from "#root/project.inlang/settings.json";

export const locales: readonly string[] = settings.locales;
export const baseLocale: string = settings.baseLocale;
export const localizedLocales: readonly string[] = locales.filter((locale) => locale !== baseLocale);

export const LOCALIZED_SITE_PATHS: ReadonlySet<string> = new Set([
  "/",
  "/download/",
  "/about/",
  "/changelog/",
  "/privacy/",
  "/terms/",
]);

export function hasLocalizedSitePath(path: string): boolean {
  const clean = path.replace(/[?#].*$/, "");
  const normalized = clean.endsWith("/") ? clean : `${clean}/`;
  return LOCALIZED_SITE_PATHS.has(normalized) || normalized === "/docs/" || normalized.startsWith("/docs/");
}

export function siteBasePath(pathname: string): string {
  const prefix = localizedLocales.find((code) => pathname === `/${code}` || pathname.startsWith(`/${code}/`));
  if (!prefix) return pathname;
  const rest = pathname.slice(prefix.length + 1);
  return rest.startsWith("/") ? rest : `/${rest}`;
}

export async function localePaths<T extends object>(
  paramsFor: (locale: string) => Promise<T[]> | T[],
): Promise<{ params: T & { locale: string } }[]> {
  const perLocale = await Promise.all(
    localizedLocales.map(async (locale) =>
      (await paramsFor(locale)).map((params) => ({ params: { ...params, locale } })),
    ),
  );
  return perLocale.flat();
}
