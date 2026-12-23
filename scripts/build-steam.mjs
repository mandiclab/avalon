// Builds the Steam edition: avalon without addons. The interface is bundled
// without the addon code (AVALON_EDITION=steam, see ui/vite.config.ts), the
// app is compiled without the `addons` feature, and the page may not load
// addon content at all. New versions come through Steam, so it does not look for
// its own either.
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";

const config = JSON.parse(readFileSync(new URL("../src-tauri/tauri.conf.json", import.meta.url), "utf8"));
const csp = config.app.security.csp
  .split(";")
  .map((rule) => rule.replace(/\s+(addon:|http:\/\/addon\.localhost)/g, ""))
  .filter((rule) => !rule.trim().startsWith("frame-src"))
  .join(";");

const result = spawnSync(
  "npx",
  ["tauri", "build", "--config", JSON.stringify({ app: { security: { csp } }, plugins: { updater: null } }), "--", "--no-default-features"],
  { stdio: "inherit", shell: true, env: { ...process.env, AVALON_EDITION: "steam" } },
);
process.exit(result.status ?? 1);
