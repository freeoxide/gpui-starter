import { expect, test } from "bun:test";
import { join } from "node:path";
import { demoBuilds } from "#src/lib/downloads";

test("ci.yml publishes every demo build the download page links to", async () => {
  const workflow = await Bun.file(join(import.meta.dir, "../../.github/workflows/ci.yml")).text();
  const files = demoBuilds.map(({ href }) => `release/${href.slice(href.lastIndexOf("/") + 1)}`);
  expect(files.filter((name) => !workflow.includes(name))).toEqual([]);
});
