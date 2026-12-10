// Games Steam is downloading right now, kept fresh while avalon is open, so
// their covers can show how far along they are.

import { api } from "./api";
import type { GameId } from "./types";

/** How much of each downloading game is done, from 0 to 1. */
export const downloads = $state<Record<GameId, number>>({});

// Steam rewrites its manifests every few seconds while downloading.
const POLL_MS = 2000;

/**
 * Keeps `downloads` up to date. `onFinished` runs when a download ends, so the
 * game shows up as installed. Returns a function that stops watching.
 */
export function watchDownloads(onFinished: () => void): () => void {
  let stopped = false;
  let timer: ReturnType<typeof setTimeout>;

  async function poll() {
    try {
      const current = await api.downloads();
      if (stopped) return;
      const now = new Set(current.map((download) => download.id));
      const finished = Object.keys(downloads).some((id) => !now.has(id));
      for (const id of Object.keys(downloads)) if (!now.has(id)) delete downloads[id];
      for (const { id, progress } of current) downloads[id] = progress;
      if (finished) onFinished();
    } catch {
      // Steam's files can be mid-write; the next poll reads them again.
    }
    if (!stopped) timer = setTimeout(poll, POLL_MS);
  }

  poll();
  return () => {
    stopped = true;
    clearTimeout(timer);
  };
}
