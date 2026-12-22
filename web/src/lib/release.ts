import { changelogSummary } from "@hmziqrs/brand-core/changelog";
import markdown from "../../../CHANGELOG.md?raw";

export const changelog = markdown;
const { latest } = changelogSummary(markdown);

if (!latest) throw new Error("CHANGELOG.md has no released version.");

export const latestVersion = latest.v;
export const footer = { status: { label: `v${latestVersion}`, href: "/changelog/" } };
