// Builds a release that avalon can also install by itself: the installer, signed,
// and updates.json, which tells the versions before it where it is.
//
// The key: made once, with `npx tauri signer generate -w <a file outside this
// folder>`. What it prints as public goes to plugins.updater.pubkey in
// src-tauri/tauri.conf.json; the file itself never comes into the repository,
// and without it no version can follow the ones already installed. For a build:
//   TAURI_SIGNING_PRIVATE_KEY           the file, or what is in it
//   TAURI_SIGNING_PRIVATE_KEY_PASSWORD  its password
// AVALON_DOWNLOADS is where the installer will be downloaded from; without it, the
// release on GitHub with this version's tag. updates.json is pushed last,
// once the installer can be downloaded there.
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = new URL("../", import.meta.url);
const { version, plugins } = JSON.parse(readFileSync(new URL("src-tauri/tauri.conf.json", root), "utf8"));
const missing = !plugins.updater.pubkey
  ? "plugins.updater.pubkey in src-tauri/tauri.conf.json is empty"
  : !process.env.TAURI_SIGNING_PRIVATE_KEY && "TAURI_SIGNING_PRIVATE_KEY is not set";
if (missing) {
  console.error(`${missing}: see the top of scripts/build-release.mjs`);
  process.exit(1);
}

const config = JSON.stringify({ bundle: { createUpdaterArtifacts: true } });
const { status } = spawnSync(
  process.execPath,
  ["node_modules/@tauri-apps/cli/tauri.js", "build", "--config", config, ...process.argv.slice(2)],
  { stdio: "inherit", cwd: root },
);
if (status !== 0) process.exit(status ?? 1);

// The systems this one builds for: what is signed, and the name of the system in updates.json.
const system = { win32: "windows", darwin: "darwin", linux: "linux" }[process.platform];
const architecture = { x64: "x86_64", arm64: "aarch64" }[process.arch];
const [folder, ending] = { win32: ["nsis", "-setup.exe.sig"], darwin: ["macos", ".app.tar.gz.sig"], linux: ["appimage", ".AppImage.sig"] }[process.platform];
const target = process.env.CARGO_TARGET_DIR ? pathToFileURL(`${resolve(process.env.CARGO_TARGET_DIR)}/`) : new URL("target/", root);
const made = new URL(`release/bundle/${folder}/`, target);
// A Mac's has no version in its name, and there is only the one.
const signature = readdirSync(made).find((name) => name.endsWith(ending) && (process.platform === "darwin" || name.includes(`_${version}_`)));
if (!signature) {
  console.error(`no signed installer of ${version} in ${made.pathname}`);
  process.exit(1);
}

// What another system has added for the same version stays.
const list = new URL("updates.json", root);
let before = {};
try {
  before = JSON.parse(readFileSync(list, "utf8"));
} catch {
  // The first one.
}
const from = process.env.AVALON_DOWNLOADS ?? `https://github.com/mandiclab/avalon/releases/download/v${version}`;
const updates = {
  version,
  pub_date: new Date().toISOString(),
  platforms: {
    ...(before.version === version ? before.platforms : {}),
    [`${system}-${architecture}`]: {
      url: `${from}/${encodeURIComponent(signature.slice(0, -".sig".length))}`,
      signature: readFileSync(new URL(signature, made), "utf8"),
    },
  },
};
writeFileSync(list, `${JSON.stringify(updates, null, 2)}\n`);
console.log(`updates.json tells of ${version} for ${Object.keys(updates.platforms).join(", ")}`);
