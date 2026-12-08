// Shared motion language: one place to tune how Avalon feels.

import { cubicOut } from "svelte/easing";
import type { TransitionConfig } from "svelte/transition";

/** Which way focus last moved: 1 = right, -1 = left. */
export type Heading = 1 | -1;

const BACKDROP_MS = 650;
const BACKDROP_SHIFT_PERCENT = 2;
const BACKDROP_ZOOM = 0.03;

/**
 * Backdrop swap that follows the direction of travel: moving right, the old
 * image drifts left while zooming in and fading out, and the new one arrives
 * from the right, settling from a slight zoom as it fades in. Mirrored for left.
 * Brisk but gentle: a quick crossfade that decelerates softly, with only a
 * hint of movement.
 */
export function backdropSwap(
  _node: Element,
  { heading, leaving }: { heading: Heading; leaving: boolean },
): TransitionConfig {
  const side = leaving ? -heading : heading;
  return {
    duration: BACKDROP_MS,
    easing: cubicOut,
    css: (t, u) =>
      `opacity: ${t}; transform: translateX(${side * BACKDROP_SHIFT_PERCENT * u}%) scale(${1 + BACKDROP_ZOOM * u});`,
  };
}
