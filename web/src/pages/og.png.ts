import type { APIRoute } from "astro";
import { siteCard } from "../lib/og";

export const GET: APIRoute = () => new Response(siteCard(), { headers: { "content-type": "image/png" } });
