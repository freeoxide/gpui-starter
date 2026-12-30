import { describe, expect, test } from "bun:test";
import { svgoOptimizer } from "astro/config";
import { join } from "node:path";

const lockfile = join(import.meta.dir, "../bun.lock");

async function lockedVersions(name: string): Promise<string[]> {
  const lock = await Bun.file(lockfile).text();
  return [...lock.matchAll(new RegExp(`\\["${name}@([^"]+)"`, "g"))].map((match) => match[1] ?? "");
}

describe("patched transitive dependencies", () => {
  test.each([
    ["css-what", ">=8.1.0"],
    ["domutils", ">4.0.2"],
  ])("every locked %s is %s", async (name, patched) => {
    const versions = await lockedVersions(name);
    expect(versions.length).toBeGreaterThan(0);
    expect(versions.filter((version) => !Bun.semver.satisfies(version, patched))).toEqual([]);
  });
});

type Plugins = NonNullable<NonNullable<Parameters<typeof svgoOptimizer>[0]>["plugins"]>;

async function optimize(body: string, plugins: Plugins): Promise<string> {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg">${body}</svg>`;
  const result = await svgoOptimizer({ plugins }).optimize(svg, "test.svg");
  return result.slice(result.indexOf(">") + 1, -"</svg>".length);
}

describe("SVGO selectors on the overridden css-select and css-what", () => {
  test("inlines combinator, class and attribute selectors", async () => {
    const body =
      '<style>g>rect.a{fill:red}[data-k="v"]{stroke:blue}</style><g><rect class="a"/><circle data-k="v"/></g>';
    expect(await optimize(body, [{ name: "inlineStyles", params: { onlyMatchedOnce: false } }])).toBe(
      '<g><rect style="fill:red"/><circle data-k="v" style="stroke:blue"/></g>',
    );
  });

  test("keeps a hidden group that has a visible descendant and drops styled hidden elements", async () => {
    const body =
      '<style>.h{display:none}</style><g visibility="hidden"><rect visibility="visible" width="1" height="1"/></g><g visibility="hidden"><path d="M0 0h1"/></g><circle class="h" r="1"/>';
    expect(await optimize(body, ["removeHiddenElems"])).toBe(
      '<style>.h{display:none}</style><g visibility="hidden"><rect visibility="visible" width="1" height="1"/></g>',
    );
  });

  test("keeps a deprecated attribute that the stylesheet selects", async () => {
    const body = '<style>[viewTarget]{fill:red}</style><view viewTarget="a" zoomAndPan="magnify"/>';
    expect(await optimize(body, [{ name: "removeDeprecatedAttrs", params: { removeUnsafe: true } }])).toBe(
      '<style>[viewTarget]{fill:red}</style><view viewTarget="a"/>',
    );
  });
});
