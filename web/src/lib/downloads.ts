import { latestVersion } from "./release";

// why: the v0.2.0 release has one asset, an Apple Silicon DMG; release.yml builds the other files from the next tag on.
const singleAsset = latestVersion === "0.2.0";

// why: asset file names must match the ones release.yml and pr-builds.yml produce; rename them in both places.
const RELEASES = "https://github.com/freeoxide/gpui-starter/releases";

export type Channel = "stable" | "latest";

interface ChannelLinks {
  version: string;
  page: string;
  macUniversal: string;
  macArm: string;
  macIntel: string;
  linuxX64: string;
  linuxArm: string;
  debugMacArm: string;
  debugLinuxX64: string;
  debugWinX64: string;
}

export interface AssetCard {
  platform: string;
  arch: string;
  file: string;
  hint: string;
  href: string;
}

function channel(tag: string, t: string): ChannelLinks {
  return {
    version: t,
    page: `${RELEASES}/tag/${tag}`,
    macUniversal: singleAsset ? "" : `${RELEASES}/download/${tag}/GPUI-Starter-${t}.dmg`,
    macArm: `${RELEASES}/download/${tag}/GPUI-Starter-${t}${singleAsset ? "" : "-aarch64"}.dmg`,
    macIntel: singleAsset ? "" : `${RELEASES}/download/${tag}/GPUI-Starter-${t}-x86_64.dmg`,
    linuxX64: singleAsset ? "" : `${RELEASES}/download/${tag}/gpui-starter-${t}-x86_64-linux.tar.gz`,
    linuxArm: singleAsset ? "" : `${RELEASES}/download/${tag}/gpui-starter-${t}-aarch64-linux.tar.gz`,
    debugMacArm: "",
    debugLinuxX64: "",
    debugWinX64: "",
  };
}

function debugChannel(): ChannelLinks {
  const t = "latest";
  return {
    version: t,
    page: `${RELEASES}/tag/${t}`,
    macUniversal: "",
    macArm: "",
    macIntel: "",
    linuxX64: "",
    linuxArm: "",
    debugMacArm: `${RELEASES}/download/${t}/gpui-starter-macos-arm64-debug-app.zip`,
    debugLinuxX64: `${RELEASES}/download/${t}/gpui-starter-linux-x86_64-debug.tar.gz`,
    debugWinX64: `${RELEASES}/download/${t}/gpui-starter-windows-x64-debug.exe`,
  };
}

export const downloadLinks: Record<Channel, ChannelLinks> = {
  stable: channel(`v${latestVersion}`, latestVersion),
  latest: debugChannel(),
};

const stable = downloadLinks.stable;
const latest = downloadLinks.latest;

const cards: Record<Channel, AssetCard[]> = {
  stable: [
    {
      platform: "macOS",
      arch: "universal",
      file: `GPUI-Starter-${stable.version}.dmg`,
      hint: "Apple Silicon and Intel in one DMG. Open it and drag GPUI Starter to Applications.",
      href: stable.macUniversal,
    },
    {
      platform: "macOS",
      arch: "Apple Silicon",
      file: stable.macArm.slice(stable.macArm.lastIndexOf("/") + 1),
      hint: "For M-series Macs. Open it and drag GPUI Starter to Applications.",
      href: stable.macArm,
    },
    {
      platform: "macOS",
      arch: "Intel",
      file: `GPUI-Starter-${stable.version}-x86_64.dmg`,
      hint: "For Intel Macs. Open it and drag GPUI Starter to Applications.",
      href: stable.macIntel,
    },
    {
      platform: "Linux",
      arch: "x86_64",
      file: `gpui-starter-${stable.version}-x86_64-linux.tar.gz`,
      hint: "Extract, then run ./install-linux.sh once to register the desktop entry. Launch with gpui-starter.",
      href: stable.linuxX64,
    },
    {
      platform: "Linux",
      arch: "ARM64",
      file: `gpui-starter-${stable.version}-aarch64-linux.tar.gz`,
      hint: "For Arm desktops and SBCs on a glibc distro. Same install-linux.sh step.",
      href: stable.linuxArm,
    },
  ],
  latest: [
    {
      platform: "macOS",
      arch: "Apple Silicon",
      file: "gpui-starter-macos-arm64-debug-app.zip",
      hint: "Unzip, then right-click GPUI Starter.app and choose Open. Ad-hoc signed debug build.",
      href: latest.debugMacArm,
    },
    {
      platform: "Linux",
      arch: "x86_64",
      file: "gpui-starter-linux-x86_64-debug.tar.gz",
      hint: "Extract, run ./install-linux.sh once to register the desktop entry, then gpui-starter/gpui-starter.",
      href: latest.debugLinuxX64,
    },
    {
      platform: "Windows",
      arch: "x64",
      file: "gpui-starter-windows-x64-debug.exe",
      hint: "Run gpui-starter.exe (debug; needs the VC++ runtime). The app writes its own Start Menu shortcut for toasts.",
      href: latest.debugWinX64,
    },
  ],
};

export const assets: Record<Channel, AssetCard[]> = {
  stable: cards.stable.filter(({ href }) => href),
  latest: cards.latest,
};
