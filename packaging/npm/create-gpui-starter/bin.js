#!/usr/bin/env node
"use strict";

const { spawnSync } = require("node:child_process");

const commands = new Set(["new", "add", "remove", "list", "status", "regen", "wizard", "tui", "help"]);
const valueFlags = new Set(["--preset", "--features", "--feature", "--modules", "--project", "--source"]);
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

const args = process.argv.slice(2);
const first = args.find((arg, index) => !arg.startsWith("-") && !valueFlags.has(args[index - 1]));
if (first !== undefined && !commands.has(first)) args.unshift("new");

const result = spawnSync(binary, args, { stdio: "inherit" });
if (result.error) {
  console.error(`create-gpui-starter: ${result.error.message}`);
  process.exit(1);
}
if (result.signal) process.kill(process.pid, result.signal);
process.exit(result.status ?? 1);
