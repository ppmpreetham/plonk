import type { APIRoute } from "astro";
import { at, description, name } from "../data";

export const GET: APIRoute = () =>
  Response.json({
    name,
    short_name: name,
    description,
    start_url: at(""),
    display: "standalone",
    background_color: "#0a0a0a",
    theme_color: "#0a84ff",
    icons: [
      { src: at("icon-192.png"), sizes: "192x192", type: "image/png" },
      { src: at("icon.png"), sizes: "512x512", type: "image/png" },
    ],
  });
