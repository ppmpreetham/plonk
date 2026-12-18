import type { APIRoute } from "astro";
import { full } from "../scripts/llms";

export const GET: APIRoute = ({ site }) => new Response(full(site), { headers: { "Content-Type": "text/plain; charset=utf-8" } });
