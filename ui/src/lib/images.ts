import { imageSources } from "./api";
import type { Game } from "./types";

/**
 * The first of `sources` that loads, fully decoded. Showing an image only once
 * it is decoded keeps large art from being decoded mid-animation, which would
 * drop frames on 60 Hz screens.
 */
export async function firstImage(sources: string[]): Promise<HTMLImageElement | undefined> {
  for (const src of sources) {
    const image = new Image();
    image.src = src;
    try {
      await image.decode();
      return image;
    } catch {
      // Missing or broken: try the next candidate.
    }
  }
  return undefined;
}

/** The same, for whoever only needs its address. */
export async function firstDecoded(sources: string[]): Promise<string | undefined> {
  return (await firstImage(sources))?.getAttribute("src") ?? undefined;
}

/** Candidates for a game's full-screen background: wide hero art, or the cover when it has none. */
export function backdropSources(game: Game): string[] {
  return [...imageSources(game.artwork.hero), ...imageSources(game.artwork.cover)];
}

const fetched = new Set<string>();

/**
 * Starts loading a game's background without decoding it, so the file is on
 * disk and in the cache (remote art is downloaded once) before it is needed.
 */
export function prefetchBackdrop(game: Game): void {
  const [src] = backdropSources(game);
  if (!src || fetched.has(src)) return;
  fetched.add(src);
  new Image().src = src;
}

/** Decodes a game's background ahead of its swap; the browser keeps the result for it. */
export function prepareBackdrop(game: Game): void {
  void firstDecoded(backdropSources(game));
}
