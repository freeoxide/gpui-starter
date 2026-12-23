import type { APIRoute } from "astro";
import { ogCard } from "#src/lib/og";

export const GET: APIRoute = () =>
  ogCard({ title: "One repo for the whole desktop app.", description: "A Rust boilerplate for GPUI" }, true);
