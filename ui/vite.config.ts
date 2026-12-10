import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

// Tauri expects a fixed dev port and a build it can embed.
export default defineConfig({
  root: import.meta.dirname,
  plugins: [svelte()],
  // Editions: the Steam one (AVALON_EDITION=steam, scripts/build-steam.mjs) is
  // built without addons; their code is dropped from the bundle entirely.
  define: { __ADDONS__: JSON.stringify(process.env.AVALON_EDITION !== "steam") },
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  build: { outDir: "dist", emptyOutDir: true, target: "es2022" },
});
