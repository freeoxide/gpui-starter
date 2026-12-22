import { docsForLocale } from "@hmziqrs/brand-core/docs-reference";
import type { DocsSearchItem } from "@hmziqrs/brand-core/props";
import { docsSite } from "./docs-site";
import { faqEntries, faqPath } from "./faq";

export async function searchItems(): Promise<DocsSearchItem[]> {
  const { pages, order } = docsForLocale(await docsSite(), "en");
  const docs = order.flatMap((key) => {
    const page = pages[key];
    return page
      ? [
          {
            title: page.title,
            href: key ? `/docs/${key}/` : "/docs/",
            slug: key,
            locale: "en",
            group: page.group ?? page.groupPath[0] ?? null,
            lede: page.lede ?? "",
          },
        ]
      : [];
  });
  const questions = (await faqEntries()).map(({ id, data }) => ({
    title: data.question,
    href: faqPath(id),
    slug: `faq/${id}`,
    locale: "en",
    group: "FAQ",
    lede: data.description,
  }));
  return [...docs, ...questions];
}
