// Games Steam is downloading right now, kept fresh while avalon is open, so
// their covers can show how far along they are, and the screen of downloads
// how fast and how much longer.

import { api } from "./api";
import type { Download, GameId } from "./types";

/** How much of each downloading game is done, from 0 to 1. */
export const downloads = $state<Record<GameId, number>>({});

/** A download as it goes. */
export interface Transfer extends Download {
  /** Bytes a second lately, and seconds left at that; null while it cannot be told. */
  speed: number | null;
  left: number | null;
}

class Transfers {
  /** What is on its way, then what waits. */
  all = $state.raw<Transfer[]>([]);
}

export const transfers = new Transfers();

// Steam rewrites its manifests every few seconds while downloading.
const POLL_MS = 2000;
/** The speed is the one of the last while: long enough for several of Steam's writes. */
const LATELY_MS = 30_000;

/** What had come of each download, when. */
const history = new Map<GameId, { at: number; downloaded: number }[]>();

function measured(download: Download, now: number): Transfer {
  const past = history.get(download.id) ?? [];
  // Begun anew (another update): what came before says nothing.
  const kept = past.filter(({ at, downloaded }) => now - at < LATELY_MS && downloaded <= download.downloaded);
  if (kept.at(-1)?.downloaded !== download.downloaded) kept.push({ at: now, downloaded: download.downloaded });
  history.set(download.id, kept);
  const [first, last] = [kept[0], kept.at(-1)];
  const speed = first && last && last.at > first.at ? ((last.downloaded - first.downloaded) / (last.at - first.at)) * 1000 : null;
  return {
    ...download,
    speed: download.phase === "downloading" ? speed : null,
    left: download.phase === "downloading" && speed ? (download.size - download.downloaded) / speed : null,
  };
}

/**
 * Keeps `downloads` up to date. `onFinished` runs when a download ends, so the
 * game shows up as installed. Returns a function that stops watching.
 */
export function watchDownloads(onFinished: () => void): () => void {
  let stopped = false;
  let timer: ReturnType<typeof setTimeout>;

  async function poll() {
    try {
      const all = await api.downloads();
      if (stopped) return;
      // On its cover is only what has begun.
      const current = all.filter(({ size, phase }) => size > 0 || phase !== "waiting");
      const now = new Set(current.map((download) => download.id));
      const finished = Object.keys(downloads).some((id) => !now.has(id));
      for (const id of Object.keys(downloads)) if (!now.has(id)) delete downloads[id];
      for (const { id, progress } of current) downloads[id] = progress;
      if (all.length > 0 || transfers.all.length > 0) {
        for (const id of history.keys()) if (!now.has(id)) history.delete(id);
        const at = performance.now();
        const waits = ({ phase }: Download) => Number(phase === "waiting");
        transfers.all = all.map((download) => measured(download, at)).sort((a, b) => waits(a) - waits(b));
      }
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
