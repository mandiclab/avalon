// Addons in the interface: the Rust commands (src-tauri/src/addons) and where
// an addon's files are served. Only bundled in editions with addons.

import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { language, say } from "../lib/lang";
import type { Tags } from "../lib/media.svelte";
import type { ShelfTheme } from "../lib/shelfThemes.svelte";

/** Something the user can set for an addon, from its `addon.json`. */
export interface AddonSetting {
  id: string;
  name: string;
  /** Its symbol, a picture in the addon's folder; avalon's own when null. */
  icon: string | null;
  /** On or off, drawn as a square with its symbol (the only kind so far). */
  type: "toggle";
  default?: boolean;
}

/** A setting's value; a toggle's is a boolean. */
export type SettingValue = boolean;

/** A shelf theme as `addon.json` writes it: files are paths in the addon's folder. */
export type AddonShelfTheme = ShelfTheme;

/** Something for the quiet screen to show; its page is a path in the addon's folder. */
export interface AddonSaver {
  id: string;
  name: string;
  page: string;
}

/** An installed addon, as `addon.json` describes it (crates/avalon-addons). */
export interface Addon {
  id: string;
  name: string;
  version: string;
  author: string;
  description: string;
  icon: string | null;
  banner: string | null;
  main: string;
  settings: AddonSetting[];
  shelfThemes: AddonShelfTheme[];
  savers: AddonSaver[];
  /** By the language's code ("sr"). */
  languages: Record<string, AddonWords>;
  /** It has code to run (one that only brings looks has none). */
  runs: boolean;
  /** Each setting's value: the user's, or its default. */
  values: Record<string, SettingValue>;
  enabled: boolean;
  /** Its folder on disk. */
  path: string;
  /** Run from the folder it is made in (while developing). */
  linked: boolean;
}

/** What an addon says about itself in another language, where it does. */
export interface AddonWords {
  description: string | null;
  /** The names of its settings, by their ids. */
  settings: Record<string, string>;
  /** The names of its savers, by their ids. */
  savers: Record<string, string>;
}

/** It, saying what it can in avalon's language. */
function inLanguage(addon: Addon): Addon {
  const words = addon.languages[language];
  if (!words) return addon;
  const settings = addon.settings.map((setting) => ({ ...setting, name: words.settings[setting.id] ?? setting.name }));
  const savers = addon.savers.map((saver) => ({ ...saver, name: words.savers[saver.id] ?? saver.name }));
  return { ...addon, description: words.description ?? addon.description, settings, savers };
}

export const addons = {
  list: () => invoke<Addon[]>("addons_list").then((all) => all.map(inLanguage)),
  /** Asks for a folder and installs the addon in it; null if cancelled. */
  install: () => invoke<Addon | null>("addons_install", { title: say.files.addon }).then((added) => added && inLanguage(added)),
  setEnabled: (id: string, enabled: boolean) => invoke<void>("addons_set_enabled", { id, enabled }),
  setSetting: (id: string, setting: string, value: SettingValue) =>
    invoke<void>("addons_set_setting", { id, setting, value }),
  uninstall: (id: string) => invoke<void>("addons_uninstall", { id }),
  openFolder: (id: string) => invoke<void>("addons_open_folder", { id }),
  files: (id: string, dir: string) => invoke<string[]>("addons_files", { id, dir }),
  folders: (id: string, dir: string) => invoke<string[]>("addons_folders", { id, dir }),
  makeFolder: (id: string, dir: string) => invoke<void>("addons_make_folder", { id, dir }),
  tags: (id: string, file: string) => invoke<Tags>("addons_tags", { id, file }),
};

// `http://addon.localhost/` on Windows, `addon://localhost/` elsewhere.
const base = convertFileSrc("", "addon");

/** URL of an addon's sandbox page, which is told what avalon speaks (src-tauri/src/addons/addon-api.js). */
export const addonPage = (id: string) => `${addonUrl(id, "")}#${language}`;

/** URL of a file inside an addon. */
export function addonUrl(id: string, file: string): string {
  const path = file.split("/").map(encodeURIComponent).join("/");
  return `${base}${encodeURIComponent(id)}/${path}`;
}
