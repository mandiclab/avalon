// The right stick flicked to a side and let go, as one spins a wheel with a
// thumb. Whoever takes it hears of it while the actions are theirs, like
// steering (steer.ts). On a keyboard it is R.

import { listener } from "./actions";

/** Tilted slowly it is no flick: from nearly upright to nearly all the way within this. */
const QUICK_MS = 160;
const UPRIGHT = 0.35;
const TILTED = 0.75;

/** 1: to the right. */
export type Way = 1 | -1;

let taken: { then: (way: Way) => void; by: ReturnType<typeof listener> } | null = null;

/** Takes the flicks; returns the function that gives them up. */
export function takeFlick(then: (way: Way) => void): () => void {
  const entry = { then, by: listener() };
  taken = entry;
  return () => {
    if (taken === entry) taken = null;
  };
}

/** True: somebody waited for it. */
export function flick(way: Way): boolean {
  if (!taken || taken.by !== listener()) return false;
  taken.then(way);
  return true;
}

/** When each stick that is tilted set off; -Infinity: it has flicked, until it is upright again. */
const setOff = new Map<number, number>();

/** From the gamepad poll: which way the right stick of `id` has just been flicked, or null. */
export function flicked(id: number, x: number, y: number, now: number): Way | null {
  if (Math.hypot(x, y) < UPRIGHT) {
    setOff.delete(id);
    return null;
  }
  const since = setOff.get(id) ?? now;
  const far = Math.abs(x) > TILTED && Math.abs(x) > Math.abs(y);
  setOff.set(id, far ? -Infinity : since);
  return far && now - since <= QUICK_MS ? (x > 0 ? 1 : -1) : null;
}
