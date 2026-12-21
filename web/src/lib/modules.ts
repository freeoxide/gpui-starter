import { parse } from "smol-toml";
import manifest from "../../../modules.toml?raw";

interface ManifestModule {
  id: string;
  label: string;
  tier: "core" | "standard" | "supported" | "experimental";
  order: number;
  requires: string[];
  pages: unknown[];
}

const parsed = parse(manifest) as unknown as { module: Record<string, ManifestModule> };

export const modules = Object.values(parsed.module)
  .map(({ id, label, tier, order, requires, pages }) => ({ id, label, tier, order, requires, pages: pages.length }))
  .toSorted((a, b) => a.order - b.order);

export const installCli = "cargo install --git https://github.com/freeoxide/gpui-starter create-gpui-starter --locked";
