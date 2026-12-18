import type { APIRoute } from "astro";
import { brief } from "../scripts/llms";

export const GET: APIRoute = ({ site }) => new Response(brief(site), { headers: { "Content-Type": "text/plain; charset=utf-8" } });
