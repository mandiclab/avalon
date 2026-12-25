import { svelte } from "@sveltejs/vite-plugin-svelte";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { defineConfig } from "vite";

// What moves by CSS says how long and along which curve: "var(--motion-scene)
// var(--ease-scene)", "900ms var(--ease-glide)". Each such curve gets a stepped
// one before it, which exists only while the graphics are on Low (src/lib/pace.ts).
const MOTION = /(var\(--motion-(\w+)\)|\b(\d+ms)) var\(--ease-([a-z-]+)\)/g;
const src = join(import.meta.dirname, "src");
const paces = new Set(
  readdirSync(src, { recursive: true, encoding: "utf8" })
    .filter((file) => /\.(svelte|css)$/.test(file))
    .flatMap((file) => [...readFileSync(join(src, file), "utf8").matchAll(MOTION)].map(([, , name, ms, ease]) => `${name ?? ms} ${ease}`)),
);
const stepped = {
  postcssPlugin: "avalon-pace",
  Declaration(declaration: { prop: string; value: string }) {
    if (!/^(transition|animation)/.test(declaration.prop) || declaration.value.includes("--step-")) return;
    const value = declaration.value.replace(MOTION, (_, lasts, name, ms, ease) => `${lasts} var(--step-${name ?? ms}-${ease}, var(--ease-${ease}))`);
    if (value !== declaration.value) declaration.value = value;
  },
};

// Tauri expects a fixed dev port and a build it can embed.
export default defineConfig({
  root: import.meta.dirname,
  plugins: [svelte()],
  // Editions: the Steam one (AVALON_EDITION=steam, scripts/build-steam.mjs) is
  // built without addons and without updating itself (Steam does that); their
  // code is dropped from the bundle entirely.
  define: {
    __ADDONS__: JSON.stringify(process.env.AVALON_EDITION !== "steam"),
    __UPDATES__: JSON.stringify(process.env.AVALON_EDITION !== "steam"),
    __VERSION__: JSON.stringify(JSON.parse(readFileSync(join(import.meta.dirname, "../src-tauri/tauri.conf.json"), "utf8")).version),
    __PACES__: JSON.stringify([...paces].map((pair) => pair.split(" "))),
  },
  css: { postcss: { plugins: [stepped] } },
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  build: {
    outDir: "dist",
    emptyOutDir: true,
    target: "es2022",
    // avalon's own windows, and the page a phone opens (src/phone).
    rollupOptions: { input: ["index.html", "phone.html"].map((page) => join(import.meta.dirname, page)) },
  },
});
