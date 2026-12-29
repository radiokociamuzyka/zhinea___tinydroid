// The website of the project: one page that says what Tinydroid is and leads to the downloads and the documentation. The workflow pages.yml publishes it, and says there
// at which address (SITE, BASE), so that a fork shows it at its own.
import { defineConfig } from "astro/config";

export default defineConfig({
  site: process.env.SITE || "https://zhinea.github.io",
  base: process.env.BASE || "/tinydroid",
  // Astro's own folder for files that are only copied is called public as well
  publicDir: "static",
  // pictures come from ../assets, where the README has them from, too
  vite: { server: { fs: { allow: [".."] } } },
});
