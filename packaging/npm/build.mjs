import { execFileSync } from "node:child_process";
import { chmodSync, cpSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../..");
const name = "gpui-starter";
const targets = [
  { target: "aarch64-apple-darwin", os: "darwin", cpu: "arm64" },
  { target: "x86_64-apple-darwin", os: "darwin", cpu: "x64" },
  { target: "aarch64-unknown-linux-gnu", os: "linux", cpu: "arm64" },
  { target: "x86_64-unknown-linux-gnu", os: "linux", cpu: "x64" },
  { target: "aarch64-pc-windows-msvc", os: "win32", cpu: "arm64" },
  { target: "x86_64-pc-windows-msvc", os: "win32", cpu: "x64" },
];

const [archives, out] = process.argv.slice(2);
if (!archives || !out) {
  console.error("usage: node packaging/npm/build.mjs <archives-dir> <out-dir>");
  process.exit(2);
}
if (existsSync(out) && readdirSync(out).length > 0) {
  console.error(`${out} is not empty`);
  process.exit(1);
}

const manifest = readFileSync(join(root, "tools/cli/Cargo.toml"), "utf8");
const version = /^version = "(.+)"$/m.exec(manifest)?.[1];
if (!version) throw new Error("no version in tools/cli/Cargo.toml");

cpSync(join(here, "launcher"), out, { recursive: true });
cpSync(join(root, "LICENSE"), join(out, "LICENSE"));

for (const { target, os, cpu } of targets) {
  const dir = join(out, "bin", `${os}-${cpu}`);
  const windows = os === "win32";
  const exe = windows ? `${name}.exe` : name;
  const archive = resolve(archives, `${name}-${target}.${windows ? "zip" : "tar.gz"}`);
  mkdirSync(dir, { recursive: true });
  if (windows) execFileSync("unzip", ["-q", archive, exe, "-d", dir]);
  else execFileSync("tar", ["-xzf", archive, "-C", dir, exe]);
  chmodSync(join(dir, exe), 0o755);
}

const manifestJson = {
  name,
  description: "Generate a Rust and GPUI desktop app with the modules you pick",
  version,
  license: "MIT",
  homepage: "https://gpui-starter.freeoxide.com/docs/cli/",
  repository: { type: "git", url: "git+https://github.com/freeoxide/gpui-starter.git", directory: "packaging/npm" },
  keywords: ["gpui", "rust", "desktop", "scaffold", "create"],
  bin: { [name]: "bin.js" },
  files: ["bin.js", "bin/"],
  engines: { node: ">=18" },
};
writeFileSync(join(out, "package.json"), `${JSON.stringify(manifestJson, null, 2)}\n`);
console.log(`Built ${name}@${version} with ${targets.length} platforms in ${out}`);
