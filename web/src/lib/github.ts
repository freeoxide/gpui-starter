// why: unauthenticated calls share a 60/hour limit per IP; 304 responses served from the ETag cache do not count.
export const GH_REPO = "freeoxide/gpui-starter";
const GH_API = `https://api.github.com/repos/${GH_REPO}`;

interface GhAsset {
  name: string;
  size: number;
  download_count: number;
}

export interface GhRelease {
  published_at: string;
  assets: GhAsset[];
}

interface GhWorkflowRun {
  status: string;
  conclusion: string | null;
  head_sha: string;
  display_title: string;
  html_url: string;
  created_at: string;
  run_started_at?: string;
}

export interface GhRunsResponse {
  workflow_runs: GhWorkflowRun[];
}

export interface GhCompare {
  ahead_by: number;
}

type GhResult<T> = { ok: true; data: T } | { ok: false; reason: "not-found" | "rate-limit" | "error" };

interface Cached<T> {
  etag: string;
  body: T;
}

// why: sessionStorage throws in some private modes, so cache reads and writes are best effort.
function readCache<T>(key: string): Partial<Cached<T>> {
  try {
    const raw = sessionStorage.getItem(key);
    return raw ? (JSON.parse(raw) as Partial<Cached<T>>) : {};
  } catch {
    return {};
  }
}

function writeCache<T>(key: string, value: Cached<T>): boolean {
  try {
    sessionStorage.setItem(key, JSON.stringify(value));
    return true;
  } catch {
    return false;
  }
}

export async function ghFetch<T>(path: string): Promise<GhResult<T>> {
  const key = `gh-etag:${path}`;
  const cached = readCache<T>(key);
  const headers: Record<string, string> = {
    Accept: "application/vnd.github+json",
    "X-GitHub-Api-Version": "2022-11-28",
  };
  if (cached.etag) headers["If-None-Match"] = cached.etag;

  try {
    const res = await fetch(`${GH_API}${path}`, { headers });
    if (res.status === 304 && cached.body !== undefined) return { ok: true, data: cached.body };
    if (res.status === 404) return { ok: false, reason: "not-found" };
    if (res.status === 429 || (res.status === 403 && res.headers.get("x-ratelimit-remaining") === "0")) {
      return { ok: false, reason: "rate-limit" };
    }
    if (!res.ok) return { ok: false, reason: "error" };

    const data = (await res.json()) as T;
    const etag = res.headers.get("ETag");
    if (etag) writeCache(key, { etag, body: data });
    return { ok: true, data };
  } catch {
    return { ok: false, reason: "error" };
  }
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KB", "MB", "GB"];
  let value = bytes / 1024;
  let i = 0;
  while (value >= 1024 && i < units.length - 1) {
    value /= 1024;
    i++;
  }
  return `${value >= 100 ? Math.round(value) : value.toFixed(1)} ${units[i]}`;
}

export function formatCount(n: number): string {
  return n >= 1000 ? `${(n / 1000).toFixed(n >= 10000 ? 0 : 1)}k` : String(n);
}

const rtf = new Intl.RelativeTimeFormat("en", { numeric: "auto" });

export function timeAgo(iso: string): string {
  const seconds = Math.max(1, Math.round((Date.now() - new Date(iso).getTime()) / 1000));
  if (seconds < 60) return rtf.format(-seconds, "second");
  const minutes = Math.round(seconds / 60);
  if (minutes < 60) return rtf.format(-minutes, "minute");
  const hours = Math.round(minutes / 60);
  if (hours < 24) return rtf.format(-hours, "hour");
  return rtf.format(-Math.round(hours / 24), "day");
}
