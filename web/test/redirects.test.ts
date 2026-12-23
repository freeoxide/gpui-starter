import { describe, expect, test } from "bun:test";
import { join } from "node:path";

type Rule = { from: string; to: string; status: string; line: string; extra: boolean };

const file = join(import.meta.dir, "../public/_redirects");

function parseRules(text: string): Rule[] {
  return text
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line.length > 0 && !line.startsWith("#"))
    .map((line) => {
      const [from = "", to = "", status = "", ...extra] = line.split(/\s+/);
      return { from, to, status, line, extra: extra.length > 0 };
    });
}

const trimSlash = (path: string) => (path.length > 1 ? path.replace(/\/$/, "") : path);

function matchesSource(source: string, path: string): boolean {
  const pattern = trimSlash(source)
    .split("*")
    .map((part) => part.replace(/[.*+?^$(){}|[\]\\]/g, "\\$&"))
    .join(".*");
  return new RegExp("^" + pattern + "$").test(trimSlash(path));
}

describe("_redirects", () => {
  test("every rule has an explicit 301", async () => {
    const rules = parseRules(await Bun.file(file).text());
    expect(rules.length).toBeGreaterThan(0);
    expect(rules.filter((rule) => rule.status !== "301" || rule.extra).map((rule) => rule.line)).toEqual([]);
  });

  test("no redirect target is itself a redirect source", async () => {
    const rules = parseRules(await Bun.file(file).text());
    const chains = rules
      .filter((rule) => {
        const target = rule.to.replace(/:[A-Za-z]+/g, "x");
        return rules.some((other) => matchesSource(other.from, target));
      })
      .map((rule) => rule.line);
    expect(chains).toEqual([]);
  });
});
