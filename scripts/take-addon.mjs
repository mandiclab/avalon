// Takes an addon into avalon: node scripts/take-addon.mjs ../the-addon
//
// An addon that comes with avalon is still a project of its own, in a folder of
// its own. This copies from there into `addons/<id>` only what avalon runs and
// shows: what its addon.json names, and its README. Nothing else in that folder
// (songs above all) can get into avalon.
import { cpSync, existsSync, readFileSync, rmSync } from "node:fs";
import { join, normalize } from "node:path";
import { fileURLToPath } from "node:url";

const from = process.argv[2];
if (!from) throw new Error("which addon? node scripts/take-addon.mjs <its folder>");

const addon = JSON.parse(readFileSync(join(from, "addon.json"), "utf8"));
if (!/^[a-z0-9-]+$/.test(addon.id)) throw new Error(`not an id: ${addon.id}`);
if (addon.shelfThemes?.length) throw new Error("the files of shelf themes are not known here yet");

const named = [addon.main ?? "main.js", addon.icon, addon.banner, ...(addon.settings ?? []).map(({ icon }) => icon)];
const files = ["addon.json", "README.md", ...new Set(named.filter(Boolean))].filter((file) => existsSync(join(from, file)));
if (files.some((file) => normalize(file).startsWith(".."))) throw new Error("a file outside the addon");

const to = fileURLToPath(new URL(`../addons/${addon.id}/`, import.meta.url));
rmSync(to, { recursive: true, force: true });
for (const file of files) cpSync(join(from, file), join(to, file));
console.log(`${addon.name} ${addon.version}: ${files.length} files into addons/${addon.id}`);
