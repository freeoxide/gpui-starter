const comparisons = ["comparison", "alternatives", "migration"];
const tutorials = ["tutorial", "beginner"];
const production = [
  "security",
  "accessibility",
  "distribution",
  "CI/CD",
  "performance",
  "testing",
  "logging",
  "telemetry",
  "crash",
  "debugging",
];

export function topicOf(slug: string, tags: readonly string[]): string {
  const has = (list: readonly string[]) => tags.some((tag) => list.includes(tag));
  if (has(comparisons) || slug.includes("-vs-")) return "Comparisons";
  if (has(tutorials)) return "Tutorials";
  if (slug.startsWith("integrating-")) return "Integrations";
  if (slug.startsWith("building-")) return "Building apps";
  return has(production) ? "Production" : "Architecture";
}

export function slugOf(label: string): string {
  return label
    .toLowerCase()
    .replaceAll("+", "p")
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");
}

export const tagPath = (tag: string): string => `/tags/${slugOf(tag)}/`;
export const topicPath = (topic: string): string => `/category/${slugOf(topic)}/`;
