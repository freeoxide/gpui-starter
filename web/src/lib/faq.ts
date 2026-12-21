import { getCollection } from "astro:content";

export const faqPath = (id: string): string => `/faq/${id}/`;

export async function faqEntries() {
  const entries = await getCollection("faq");
  return entries.toSorted((a, b) => a.data.order - b.data.order);
}
