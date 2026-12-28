/** Widths of the touchpad, as they count for a cursor: about a millimetre of a slow finger. */
const FAR = 0.007;
const PAUSE_MS = 200;

/** A hand resting on the touchpad is never quite still: a cursor that has gone comes back only for a finger that goes somewhere. */
export class Stir {
  #x = 0;
  #y = 0;
  #last = -Infinity;

  /** It went this far on. True: that is somewhere. */
  by(x: number, y: number): boolean {
    const now = performance.now();
    if (now - this.#last > PAUSE_MS) [this.#x, this.#y] = [0, 0];
    this.#last = now;
    this.#x += x;
    this.#y += y;
    if (Math.hypot(this.#x, this.#y) < FAR) return false;
    this.#last = -Infinity;
    return true;
  }
}
