import { localizedChrome, localizedHrefFor } from "@hmziqrs/brand-core/i18n/routing";
import { brandkit_kit_changelog_latest_release } from "$paraglide/messages/brandkit_kit_changelog_latest_release.js";
import { brandkit_pages_nav_about } from "$paraglide/messages/brandkit_pages_nav_about.js";
import { brandkit_pages_nav_blog } from "$paraglide/messages/brandkit_pages_nav_blog.js";
import { brandkit_pages_nav_changelog } from "$paraglide/messages/brandkit_pages_nav_changelog.js";
import { brandkit_pages_nav_docs } from "$paraglide/messages/brandkit_pages_nav_docs.js";
import { brandkit_pages_nav_faq } from "$paraglide/messages/brandkit_pages_nav_faq.js";
import { brandkit_pages_nav_get_started } from "$paraglide/messages/brandkit_pages_nav_get_started.js";
import { site_chrome_footer_architecture } from "$paraglide/messages/site_chrome_footer_architecture.js";
import { site_chrome_footer_col_community } from "$paraglide/messages/site_chrome_footer_col_community.js";
import { site_chrome_footer_col_docs } from "$paraglide/messages/site_chrome_footer_col_docs.js";
import { site_chrome_footer_col_legal } from "$paraglide/messages/site_chrome_footer_col_legal.js";
import { site_chrome_footer_forms } from "$paraglide/messages/site_chrome_footer_forms.js";
import { site_chrome_footer_generator } from "$paraglide/messages/site_chrome_footer_generator.js";
import { site_chrome_footer_i18n } from "$paraglide/messages/site_chrome_footer_i18n.js";
import { site_chrome_footer_issues } from "$paraglide/messages/site_chrome_footer_issues.js";
import { site_chrome_footer_license } from "$paraglide/messages/site_chrome_footer_license.js";
import { site_chrome_footer_performance } from "$paraglide/messages/site_chrome_footer_performance.js";
import { site_chrome_footer_privacy } from "$paraglide/messages/site_chrome_footer_privacy.js";
import { site_chrome_footer_terms } from "$paraglide/messages/site_chrome_footer_terms.js";
import { site_chrome_footer_themes } from "$paraglide/messages/site_chrome_footer_themes.js";
import { site_chrome_nav_download } from "$paraglide/messages/site_chrome_nav_download.js";
import { site_chrome_tagline } from "$paraglide/messages/site_chrome_tagline.js";
import { getLocale } from "$paraglide/runtime.js";
import { baseLocale, hasLocalizedSitePath, locales, siteBasePath } from "#src/lib/locale-paths";
import { latestVersion } from "#src/lib/release";
import site from "#src/site";

type LocaleLocals = { locale?: string; originalPathname?: string; originalPath?: string };
type LabelFn = () => string;

const LABELS: Readonly<Record<string, LabelFn>> = {
  Docs: brandkit_pages_nav_docs,
  Blog: brandkit_pages_nav_blog,
  Download: site_chrome_nav_download,
  Documentation: site_chrome_footer_col_docs,
  Community: site_chrome_footer_col_community,
  Legal: site_chrome_footer_col_legal,
  "Get started": brandkit_pages_nav_get_started,
  "Project generator": site_chrome_footer_generator,
  Themes: site_chrome_footer_themes,
  i18n: site_chrome_footer_i18n,
  Forms: site_chrome_footer_forms,
  Changelog: brandkit_pages_nav_changelog,
  Architecture: site_chrome_footer_architecture,
  Performance: site_chrome_footer_performance,
  FAQ: brandkit_pages_nav_faq,
  About: brandkit_pages_nav_about,
  Issues: site_chrome_footer_issues,
  "Privacy policy": site_chrome_footer_privacy,
  "Terms of use": site_chrome_footer_terms,
  "MIT license": site_chrome_footer_license,
};

function translate(label: string): string {
  return LABELS[label]?.() ?? label;
}

export function siteChrome(locals: LocaleLocals, pathname: string) {
  const locale = locals.locale ?? getLocale();
  const basePath = siteBasePath(locals.originalPathname ?? pathname);
  const rawGo = localizedHrefFor(locale, {
    locales,
    baseLocale,
    basePath: site.basePath,
    trailingSlash: site.trailingSlash,
  });
  const go = (href: string): string => (hasLocalizedSitePath(href) ? rawGo(href) : href);
  const { nav, footer } = localizedChrome(site, go);
  const localizedNav = {
    ...nav,
    links: nav.links.map((link) => ({ ...link, label: translate(link.label) })),
    cta: nav.cta ? { ...nav.cta, label: translate(nav.cta.label) } : undefined,
  };
  const localizedColumns = footer.columns.map((column) => ({
    ...column,
    title: translate(column.title),
    links: column.links.map((link) => ({ ...link, label: translate(link.label) })),
  }));
  const status = {
    label: `${brandkit_kit_changelog_latest_release()} v${latestVersion}`,
    href: go("/changelog/"),
  };
  const switcherHref = (code: string): string => {
    const target = hasLocalizedSitePath(basePath) ? basePath : "/";
    return localizedHrefFor(code, {
      locales,
      baseLocale,
      basePath: site.basePath,
      trailingSlash: site.trailingSlash,
    })(target);
  };
  return {
    locale,
    basePath,
    go,
    nav: localizedNav,
    footer: { ...footer, columns: localizedColumns, status, lede: site_chrome_tagline() },
    switcherHref,
  };
}
