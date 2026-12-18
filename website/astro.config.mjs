import sitemap from "@astrojs/sitemap";
import { defineConfig } from "astro/config";

export default defineConfig({
  site: "https://plonk.preetham.top",
  trailingSlash: "always",
  integrations: [sitemap()],
});
