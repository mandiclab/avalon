// Going up and down with the button held: rows of games go by faster than
// anything in them could turn or come nearer. Until it is over they pass as
// they stand, and only the game it ends at is brought out.

/** Steps closer together than this are one going (a held button repeats every 110 ms). */
const QUICK_MS = 260;
/** This long after the last step it has ended. */
const REST_MS = 150;

export class Hurry {
  /** Rows are being gone through one after another. */
  on = $state(false);
  #stepped = -Infinity;
  #rest = 0;

  /** A step up or down is made. */
  step() {
    const now = performance.now();
    this.on = now - this.#stepped < QUICK_MS;
    this.#stepped = now;
    clearTimeout(this.#rest);
    this.#rest = window.setTimeout(() => (this.on = false), REST_MS);
  }

  stop() {
    clearTimeout(this.#rest);
  }
}
