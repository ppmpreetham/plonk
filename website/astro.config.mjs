import sitemap from "@astrojs/sitemap";
import { defineConfig } from "astro/config";

export default defineConfig({
  site: "https://ppmpreetham.github.io",
  base: "/plonk",
  trailingSlash: "always",
  integrations: [sitemap()],
});
