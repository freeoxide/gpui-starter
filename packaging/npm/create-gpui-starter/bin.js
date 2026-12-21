#!/usr/bin/env node
"use strict";

const { spawnSync } = require("node:child_process");

const commands = new Set(["new", "add", "remove", "list", "status", "regen", "wizard", "tui", "help"]);
const exe = process.platform === "win32" ? "create-gpui-starter.exe" : "create-gpui-starter";
const platformPackage = `create-gpui-starter-${process.platform}-${process.arch}`;

let binary;
try {
  binary = require.resolve(`${platformPackage}/${exe}`);
} catch {
  console.error(`create-gpui-starter: ${platformPackage} is not installed.`);
  console.error("Reinstall without --omit=optional. If your platform has no prebuilt binary, build it with:");
  console.error("  cargo install --git https://github.com/freeoxide/gpui-starter create-gpui-starter --locked");
  process.exit(1);
}

// `npm create gpui-starter my-app` passes only the project name.
const args = process.argv.slice(2);
if (args.length > 0 && !args[0].startsWith("-") && !commands.has(args[0])) args.unshift("new");

const result = spawnSync(binary, args, { stdio: "inherit" });
if (result.error) {
  console.error(`create-gpui-starter: ${result.error.message}`);
  process.exit(1);
}
process.exit(result.status ?? 1);
