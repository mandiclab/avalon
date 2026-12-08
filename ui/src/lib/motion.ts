// Shared motion language: one place to tune how Avalon feels.

import { sineInOut } from "svelte/easing";
import type { TransitionConfig } from "svelte/transition";

/** Which way focus last moved: 1 = right, -1 = left. */
export type Heading = 1 | -1;

const BACKDROP_MS = 1100;
const BACKDROP_SHIFT_PERCENT = 1.5;
const BACKDROP_ZOOM = 0.025;

/**
 * Backdrop swap that follows the direction of travel: moving right, the old
 * image drifts left while zooming in and fading out, and the new one arrives
 * from the right, settling from a slight zoom as it fades in. Mirrored for left.
 * Kept subtle: mostly a soft crossfade with just a hint of movement.
 */
export function backdropSwap(
  _node: Element,
  { heading, leaving }: { heading: Heading; leaving: boolean },
): TransitionConfig {
  const side = leaving ? -heading : heading;
  return {
    duration: BACKDROP_MS,
    easing: sineInOut,
    css: (t, u) =>
      `opacity: ${t}; transform: translateX(${side * BACKDROP_SHIFT_PERCENT * u}%) scale(${1 + BACKDROP_ZOOM * u});`,
  };
}
