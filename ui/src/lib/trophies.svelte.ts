// The trophies of the games with every achievement, for their cabinet. Kept
// between visits: it opens with what was there, and what is new comes in.

import { api } from "./api";
import type { Trophy } from "./types";

class Trophies {
  /** The newest first; null until read once. */
  all = $state.raw<Trophy[] | null>(null);
}

export const trophies = new Trophies();

export async function readTrophies(): Promise<void> {
  const read = await api.trophies();
  // Nothing new, as most of the time: nothing on screen is touched.
  if (JSON.stringify(read) !== JSON.stringify(trophies.all)) trophies.all = read;
}
