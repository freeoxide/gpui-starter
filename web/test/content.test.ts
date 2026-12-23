import { describe, expect, test } from "bun:test";
import { join } from "node:path";
import { baseLocale, localizedLocales } from "#src/lib/locale-paths";
import { slugOf } from "#src/lib/topics";

const content = join(import.meta.dir, "../src/content");

async function filesIn(dir: string, pattern: string): Promise<string[]> {
  const found: string[] = [];
  for await (const file of new Bun.Glob(pattern).scan({ cwd: dir })) found.push(file);
  return found.toSorted();
}

function frontmatterTags(source: string): string[] {
  const match = /^tags:\s*\[(.*)\]\s*$/m.exec(source);
  if (!match) return [];
  return (match[1] ?? "")
    .split(",")
    .map((tag) => tag.trim().replace(/^["']|["']$/g, ""))
    .filter((tag) => tag.length > 0);
}

function idsIn(files: string[]): Set<string> {
  return new Set(files.map((file) => file.replace(/\.md$/, "")));
}

function baseDocSlug(file: string): string {
  const id = file.replace(/\.md$/, "");
  const [first = "", ...rest] = id.split("/");
  return localizedLocales.includes(first) && rest.length > 0 ? rest.join("/") : id;
}

describe("blog tags", () => {
  test("every tag maps to a non-empty slug, and no two tags share one", async () => {
    const tags = new Set<string>();
    for (const file of await filesIn(join(content, "blog"), "*.md")) {
      for (const tag of frontmatterTags(await Bun.file(join(content, "blog", file)).text())) tags.add(tag);
    }
    expect(tags.size).toBeGreaterThan(0);

    const tagsBySlug = new Map<string, string[]>();
    for (const tag of tags) {
      const slug = slugOf(tag);
      tagsBySlug.set(slug, [...(tagsBySlug.get(slug) ?? []), tag]);
    }
    const empty = [...tags].filter((tag) => slugOf(tag) === "");
    const shared = [...tagsBySlug].filter(([, list]) => list.length > 1);
    expect(empty).toEqual([]);
    expect(shared).toEqual([]);
  });
});

describe("docs groups", () => {
  test("every docs page is listed in a group in src/lib/docs-site.ts and translated for each locale", async () => {
    const allFiles = await filesIn(join(content, "docs"), "**/*.md");
    const pages = new Set(allFiles.map(baseDocSlug));
    const source = await Bun.file(join(import.meta.dir, "../src/lib/docs-site.ts")).text();
    const groups = source.slice(source.indexOf("const groups"), source.indexOf("\n};"));
    const listed = new Set<string>();
    for (const [, body = ""] of groups.matchAll(/\[([^\]]*)\]/g)) {
      for (const [, id = ""] of body.matchAll(/"([^"]+)"/g)) listed.add(id);
    }
    expect([...pages].filter((id) => !listed.has(id))).toEqual([]);

    const baseDocs = idsIn(await filesIn(join(content, "docs"), "*.md"));
    for (const locale of localizedLocales) {
      const localized = idsIn(await filesIn(join(content, "docs", locale), "*.md"));
      const missing = [...baseDocs].filter((id) => !localized.has(id));
      expect({ locale, missing }).toEqual({ locale, missing: [] });
    }
  });
});

describe("internal links", () => {
  test("every /docs, /blog and /faq link resolves to a content file", async () => {
    const pools: Record<string, Set<string>> = {
      docs: idsIn(await filesIn(join(content, "docs"), "*.md")),
      blog: idsIn(await filesIn(join(content, "blog"), "*.md")),
      faq: idsIn(await filesIn(join(content, "faq"), "*.md")),
    };
    const localePrefix = localizedLocales.length > 0 ? `(?:\\/(?:${localizedLocales.join("|")}))?` : "";
    const linkPattern = new RegExp(`\\]\\((${localePrefix}\\/(?:docs|blog|faq)(?=[/#?)\\s])[^)\\s#?]*)`, "g");
    const broken: string[] = [];
    for (const file of await filesIn(content, "**/*.md")) {
      const source = await Bun.file(join(content, file)).text();
      for (const [, path = ""] of source.matchAll(linkPattern)) {
        const parts = path.split("/").filter((part) => part.length > 0);
        const first = parts[0] ?? "";
        const [section = "", ...rest] =
          localizedLocales.includes(first) && first !== baseLocale ? parts.slice(1) : parts;
        const id = rest.join("/");
        if (id === "") continue;
        if (!pools[section]?.has(id)) broken.push(file + " -> " + path);
      }
    }
    expect(broken).toEqual([]);
  });
});
