import { execFileSync } from "node:child_process";
import { chmodSync, cpSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../..");
const name = "create-gpui-starter";
const targets = [
  { target: "aarch64-apple-darwin", os: "darwin", cpu: "arm64" },
  { target: "x86_64-apple-darwin", os: "darwin", cpu: "x64" },
  { target: "aarch64-unknown-linux-musl", os: "linux", cpu: "arm64" },
  { target: "x86_64-unknown-linux-musl", os: "linux", cpu: "x64" },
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

const manifest = readFileSync(join(root, "tools/create-gpui-starter/Cargo.toml"), "utf8");
const version = /^version = "(.+)"$/m.exec(manifest)?.[1];
if (!version) throw new Error("no version in tools/create-gpui-starter/Cargo.toml");

const shared = {
  version,
  license: "MIT",
  homepage: "https://gpui-starter.freeoxide.com/docs/cli/",
  repository: { type: "git", url: "git+https://github.com/freeoxide/gpui-starter.git", directory: "packaging/npm" },
};

const writePackage = (dir, contents) => writeFileSync(join(dir, "package.json"), `${JSON.stringify(contents, null, 2)}\n`);

const optionalDependencies = {};
for (const { target, os, cpu } of targets) {
  const packageName = `${name}-${os}-${cpu}`;
  const dir = join(out, packageName);
  const windows = os === "win32";
  const exe = windows ? `${name}.exe` : name;
  const archive = resolve(archives, `${name}-${target}.${windows ? "zip" : "tar.gz"}`);
  mkdirSync(dir, { recursive: true });
  if (windows) execFileSync("unzip", ["-q", archive, exe, "-d", dir]);
  else execFileSync("tar", ["-xzf", archive, "-C", dir, exe]);
  chmodSync(join(dir, exe), 0o755);
  cpSync(join(root, "LICENSE"), join(dir, "LICENSE"));
  writeFileSync(
    join(dir, "README.md"),
    `# ${packageName}\n\nThe ${os} ${cpu} binary for [${name}](https://www.npmjs.com/package/${name}). Install that package instead.\n`,
  );
  writePackage(dir, {
    name: packageName,
    description: `${name} binary for ${os} ${cpu}`,
    ...shared,
    os: [os],
    cpu: [cpu],
    files: [exe],
  });
  optionalDependencies[packageName] = version;
}

const main = join(out, name);
cpSync(join(here, name), main, { recursive: true });
cpSync(join(root, "LICENSE"), join(main, "LICENSE"));
writePackage(main, {
  name,
  description: "Generate a Rust and GPUI desktop app with the modules you pick",
  ...shared,
  keywords: ["gpui", "rust", "desktop", "scaffold", "create"],
  bin: { [name]: "bin.js" },
  files: ["bin.js"],
  engines: { node: ">=18" },
  optionalDependencies,
});
console.log(`Built ${targets.length + 1} packages at ${version} in ${out}`);
