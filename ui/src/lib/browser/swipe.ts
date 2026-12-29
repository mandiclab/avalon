// Two fingers across go through the pages, as on a laptop: to the right back, to
// the left forward. Only where nothing under them goes across by itself: a shelf
// does, until it is at its end as they begin. The page says so (page.js), once
// for each go of the fingers.

/** Fingers that stop this long begin anew. */
const PAUSE_MS = 180;
/** So much of the touchpad's width has to be gone, what goes on by itself with it... */
const FAR = 0.3;
/** ...and so many times further across than up or down. */
const LEVEL = 2;

/** Which way a page would go: -1 to the left, 1 to the right. */
export type Way = -1 | 1;

export class Swipe {
  #go: (way: Way) => void;
  #x = 0;
  #y = 0;
  #last = -Infinity;
  /** What the page answered first; null: nothing yet. */
  #free: Way | "none" | null = null;

  constructor(go: (way: Way) => void) {
    this.#go = go;
  }

  /** Two fingers went this far (1: across all of the pad). */
  by(x: number, y: number): void {
    const now = performance.now();
    if (now - this.#last > PAUSE_MS) [this.#x, this.#y, this.#free] = [0, 0, null];
    this.#last = now;
    this.#x += x;
    this.#y += y;
    this.#look();
  }

  told(way: Way, free: boolean): void {
    this.#free ??= free ? way : "none";
    this.#look();
  }

  #look(): void {
    if (performance.now() - this.#last > PAUSE_MS || Math.abs(this.#x) < FAR || Math.abs(this.#x) < LEVEL * Math.abs(this.#y)) return;
    // What is under the fingers goes with them.
    const way = this.#x > 0 ? -1 : 1;
    if (this.#free !== way) return;
    this.#free = "none";
    this.#go(way);
  }
}
