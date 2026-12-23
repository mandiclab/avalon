// Runs Tauri (`npm run dev`, `npm run build`) with what avalon's Rust side needs
// to be built. That is CMake, for SDL (crates/avalon-pads). On Windows it comes
// with the C++ Build Tools, but not where programs are looked for, so it is
// found here; one that is installed on its own goes first.
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { delimiter, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const TAURI = fileURLToPath(new URL("../node_modules/@tauri-apps/cli/tauri.js", import.meta.url));

/** The folder CMake is in, where it has to be told of. */
function cmake() {
  if (process.platform !== "win32") return null;
  if (process.env.PATH?.split(delimiter).some((folder) => existsSync(join(folder, "cmake.exe")))) return null;
  const vswhere = join(process.env["ProgramFiles(x86)"] ?? "", "Microsoft Visual Studio/Installer/vswhere.exe");
  if (!existsSync(vswhere)) return null;
  const [found] = execFileSync(
    vswhere,
    ["-latest", "-products", "*", "-find", "Common7/IDE/CommonExtensions/Microsoft/CMake/CMake/bin"],
    { encoding: "utf8" },
  ).split(/\r?\n/);
  return found || null;
}

/** Runs Tauri with `args`; returns what it ended with. */
export function tauri(args, env = {}) {
  const folder = cmake();
  const { status } = spawnSync(process.execPath, [TAURI, ...args], {
    stdio: "inherit",
    cwd: new URL("../", import.meta.url),
    env: { ...process.env, ...(folder && { PATH: `${folder}${delimiter}${process.env.PATH}` }), ...env },
  });
  return status ?? 1;
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) process.exit(tauri(process.argv.slice(2)));
