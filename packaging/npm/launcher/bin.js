#!/usr/bin/env node
"use strict";

const { spawnSync } = require("node:child_process");
const { existsSync } = require("node:fs");
const { join } = require("node:path");

const commands = new Set(["new", "add", "remove", "list", "status", "regen", "wizard", "tui", "app", "help"]);
const valueFlags = new Set(["--preset", "--features", "--feature", "--modules", "--project", "--source"]);
const exe = process.platform === "win32" ? "gpui-starter.exe" : "gpui-starter";
const platform = `${process.platform}-${process.arch}`;
const binary = join(__dirname, "bin", platform, exe);

if (!existsSync(binary)) {
  console.error(`gpui-starter: no prebuilt binary for ${platform}. Build it with:`);
  console.error("  cargo install gpui-starter --locked");
  process.exit(1);
}

const args = process.argv.slice(2);
const first = args.find((arg, index) => !arg.startsWith("-") && !valueFlags.has(args[index - 1]));
if (first !== undefined && !commands.has(first)) args.unshift("new");

const result = spawnSync(binary, args, { stdio: "inherit" });
if (result.error) {
  console.error(`gpui-starter: ${result.error.message}`);
  process.exit(1);
}
const missingLibrary = 127;
if (process.platform === "linux" && result.status === missingLibrary) {
  console.error("gpui-starter needs GTK 4.14 and glibc 2.39 or later. On Ubuntu 24.04: sudo apt install libgtk-4-1");
}
if (result.signal) process.kill(process.pid, result.signal);
process.exit(result.status ?? 1);
