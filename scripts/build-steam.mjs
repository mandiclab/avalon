// Builds the Steam edition: avalon without addons. The interface is bundled
// without the addon code (AVALON_EDITION=steam, see ui/vite.config.ts), the
// app is compiled without the `addons` feature, and the page may not load
// addon content at all. New versions come through Steam, so it does not look for
// its own either.
import { readFileSync } from "node:fs";
import { tauri } from "./tauri.mjs";

const config = JSON.parse(readFileSync(new URL("../src-tauri/tauri.conf.json", import.meta.url), "utf8"));
const csp = config.app.security.csp
  .split(";")
  .map((rule) => rule.replace(/\s+(addon:|http:\/\/addon\.localhost)/g, ""))
  .filter((rule) => !rule.trim().startsWith("frame-src"))
  .join(";");

const own = JSON.stringify({ app: { security: { csp } }, plugins: { updater: null } });
process.exit(tauri(["build", "--config", own, "--", "--no-default-features"], { AVALON_EDITION: "steam" }));
