// The lanes of games on Home (the row's own, then the pinned shelves) sliding
// past one another: the shown one stands in the row, those before it have gone
// up and away, the next wait below. How much is seen of a lane follows from
// where it is, not from which one was asked for last: gone through quickly they
// pass by like a list, each whole as it comes through the row.

import { cubicOut } from "svelte/easing";
import { duration } from "./motion";
import { covered, GLIDE_MS } from "./scroll";

/** A lane going up has faded away by the time it is a lane's height off; most of it goes early, before the title. */
const seen = (above: number) => (above <= 0 ? 1 : Math.max(1 - above, 0) ** 2);
/** From one lane to the next. */
export const LANE_VH = 34;
/** The curves are handed to the compositor drawn through points this far apart (ms). */
const POINT_MS = 24;

export interface Lanes {
  /** Slides until lane `level` stands in the row; `quick`: the lanes are being gone through one after another. */
  to: (level: number, quick: boolean) => void;
  stop: () => void;
}

/** `stack`: the lanes in order, all in one element that slides (LANE_VH apart). It starts at `level`. */
export function slideLanes(stack: HTMLElement, lane: (at: number) => HTMLElement | null, level: number): Lanes {
  let from = level;
  let target = level;
  let quickly = false;
  let started = -Infinity;
  let running: Animation[] = [];

  const length = () => (quickly ? GLIDE_MS : duration.scene);
  const at = (elapsed: number) => {
    const share = quickly ? covered(elapsed) : cubicOut(Math.min(elapsed / length(), 1));
    return from + (target - from) * share;
  };
  const place = (position: number) => `translateY(${(-position * LANE_VH).toFixed(3)}vh)`;
  const settle = () => {
    stack.style.transform = place(target);
    for (let k = 0, one = lane(0); one; one = lane(++k)) one.style.opacity = `${seen(target - k)}`;
  };
  settle();

  return {
    to(next, quick) {
      const now = performance.now();
      if (next === target) return settle(); // A lane may have come or gone.
      from = at(now - started);
      target = next;
      quickly = quick;
      started = now;
      running.forEach((animation) => animation.cancel());
      settle();
      const count = Math.round(length() / POINT_MS);
      const points = Array.from({ length: count + 1 }, (_, i) => at((i / count) * length()));
      const timing = { duration: length() };
      running = [stack.animate(points.map((position) => ({ transform: place(position) })), timing)];
      const [low, high] = [Math.min(from, target), Math.max(from, target)];
      for (let k = 0, one = lane(0); one; one = lane(++k)) {
        // Below the row all the way, or gone all the way: nothing of it changes.
        if (high <= k || low >= k + 1) continue;
        running.push(one.animate(points.map((position) => ({ opacity: seen(position - k) })), timing));
      }
    },
    stop: () => running.forEach((animation) => animation.cancel()),
  };
}
