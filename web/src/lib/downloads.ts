import { siApple, siLinux, siNpm, siWindows } from "@hmziqrs/brand-core/brand-icons";
import { siBun, siRust } from "simple-icons";
import { installCli, repo } from "#src/site";

const demo = `${repo}/releases/download/latest`;

export const releasesPage = `${repo}/releases`;

// why: pr-builds.yml publishes these file names, so rename them in both places.
export const demoBuilds = [
  { os: "macOS", arch: "Apple Silicon", icon: siApple, href: `${demo}/gpui-starter-macos-arm64-debug-app.zip` },
  { os: "Windows", arch: "x64", icon: siWindows, href: `${demo}/gpui-starter-windows-x64-debug.exe` },
  { os: "Linux", arch: "x86_64", icon: siLinux, href: `${demo}/gpui-starter-linux-x86_64-debug.tar.gz` },
];

const shellInstall = "curl -fsSL https://gpui-starter.freeoxide.com/install.sh | sh";

export const cliInstalls = [
  { label: "macOS", icon: siApple, command: shellInstall },
  { label: "Linux", icon: siLinux, command: shellInstall },
  { label: "Windows", icon: siWindows, command: "irm https://gpui-starter.freeoxide.com/install.ps1 | iex" },
  { label: "npm", icon: siNpm, command: "npm install -g gpui-starter" },
  { label: "Bun", icon: siBun, command: "bun install -g gpui-starter" },
  { label: "Cargo", icon: siRust, command: installCli },
];
