// The computer's own sound (src-tauri/src/sound): how loud it is and what it
// comes out of. The system's, not avalon's: it stays as it is set here.

import { api } from "./api";
import { say } from "./lang";
import { stepped } from "./loudness";
import type { Sound } from "./types";

export const sound = $state<Sound>({ volume: null, outputs: [], chosen: null });

/** Asks the system again: it may have been changed elsewhere, and outputs come and go. */
export async function readSound(): Promise<void> {
  Object.assign(sound, await api.sound());
}

let asked: number | null = null;
let setting = false;
/** Shown at once; of many presses in a row only the last one that waits is set. */
export async function setComputerVolume(level: number): Promise<void> {
  sound.volume = level;
  asked = level;
  if (setting) return;
  setting = true;
  try {
    while (asked !== null) {
      const next = asked;
      asked = null;
      await api.soundVolume(next);
    }
  } finally {
    setting = false;
  }
}

/** A step louder or quieter; false at the end of it. */
export function stepVolume(by: 1 | -1): boolean {
  if (sound.volume === null) return false;
  const next = stepped(sound.volume, by);
  if (next === null) return false;
  setComputerVolume(next).catch(() => {});
  return true;
}

export async function chooseOutput(id: string): Promise<void> {
  Object.assign(sound, await api.soundOutput(id));
}

export const outputName = () => sound.outputs.find((output) => output.id === sound.chosen)?.name ?? say.settings.none;
