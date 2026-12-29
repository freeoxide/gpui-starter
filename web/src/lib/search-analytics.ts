import { logAnalyticsEvent } from "@hmziqrs/brand-core/firebase-analytics";

interface SearchDetail {
  query?: string;
  results?: number;
  locale?: string;
}

window.addEventListener("docs-search", (event) => {
  const detail: SearchDetail = event instanceof CustomEvent ? event.detail : {};
  logAnalyticsEvent("search", {
    surface: "docs",
    query_length: Math.min(200, detail.query?.length ?? 0),
    result_count: detail.results ?? 0,
    locale: detail.locale,
  });
});
