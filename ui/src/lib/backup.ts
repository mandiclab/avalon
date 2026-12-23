// A backup of what the user has made of avalon (src-tauri/src/backup.rs). The interface adds
// what it keeps itself: the settings, the browser's sites, the looks of Media.

import { invoke } from "@tauri-apps/api/core";
import { forFileName } from "./format";
import { say } from "./lang";

/** Saves one on the desktop; returns its name. */
export function saveBackup(): Promise<string> {
  const kept = Object.entries(localStorage).filter(([key]) => key.startsWith("avalon."));
  return invoke<string>("backup_save", { when: forFileName(new Date()), interface: JSON.stringify(Object.fromEntries(kept)) });
}

/** Lets the user pick one and looks it through; false if they picked none. */
export const openBackup = (): Promise<boolean> => invoke<boolean>("backup_open", { title: say.files.backup, files: say.files.backupKind });

/** Puts the one that was opened in place of what there is: avalon starts again. */
export const restoreBackup = (): Promise<void> => invoke("backup_restore");
