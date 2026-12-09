// Avalon's motion system: every animation in the app uses one of these
// templates, so the whole interface moves the same way. Agreed values are
// recorded in dogovori.md; change them here, nowhere else.
//
// The same tokens are exposed to CSS as custom properties (see applyMotionTokens):
//   var(--motion-scene), var(--motion-element), var(--motion-micro),
//   var(--motion-sweep), var(--motion-pan), var(--motion-ambient), var(--motion-twinkle), var(--motion-press), var(--motion-glide), var(--ease-out), var(--ease-in-out),
//   var(--ease-scene), var(--ease-drift), var(--ease-glide).

import { cubicOut, quartOut, quintOut } from "svelte/easing";
import type { TransitionConfig } from "svelte/transition";

/** Durations in milliseconds. */
export const duration = {
  /** Whole-screen changes: backdrop swap, switching views. */
  scene: 650,
  /** One element changing: focus, shelf scroll, title. */
  element: 280,
  /** Rearranging: a game carried along the row and its neighbours making room. */
  glide: 450,
  /** A tile pressed in and released: adding or removing a game. */
  press: 380,
  /** Small property changes: outline color, dimming. */
  micro: 160,
  /** Highlight sweeping across a newly focused tile. */
  sweep: 1800,
  /** One leg of the slow backdrop drift. */
  pan: 30_000,
  /** One leg of the theme's drifting lights (the slowest light takes 1.6x). */
  ambient: 40_000,
  /** One twinkle of a game's light in the theme (each light varies it). */
  twinkle: 4000,
} as const;

/** CSS easing curves. No overshoot anywhere: motion settles, it never bounces. */
export const easing = {
  /** Default for anything entering or moving: quick start, gentle stop. Same curve as `quintOut`. */
  out: "cubic-bezier(0.22, 1, 0.36, 1)",
  /** Soft at both ends, for ambient effects. */
  inOut: "cubic-bezier(0.45, 0, 0.25, 1)",
  /** Scene changes: an even glide that stays visible for its whole length. Same curve as `cubicOut`. */
  scene: "cubic-bezier(0.33, 1, 0.68, 1)",
  /** Starts moving at once and only eases into the end, for the backdrop drift. */
  drift: "cubic-bezier(0.2, 0.25, 0.55, 1)",
  /** Rearranging: a decided start that eases into a soft landing, gentler than
      expo. Same curve as `quartOut`. */
  glide: "cubic-bezier(0.25, 1, 0.5, 1)",
} as const;

/** Exposes the tokens as CSS custom properties on `root`. Call once at startup. */
export function applyMotionTokens(root: HTMLElement): void {
  for (const [name, ms] of Object.entries(duration)) {
    root.style.setProperty(`--motion-${name}`, `${ms}ms`);
  }
  root.style.setProperty("--ease-out", easing.out);
  root.style.setProperty("--ease-in-out", easing.inOut);
  root.style.setProperty("--ease-scene", easing.scene);
  root.style.setProperty("--ease-drift", easing.drift);
  root.style.setProperty("--ease-glide", easing.glide);
}

/** For `animate:flip` while rearranging; matches `--motion-glide` and `--ease-glide`. */
export const glide = { duration: duration.glide, easing: quartOut };

const BACKDROP_SHIFT_PERCENT = 2;
const BACKDROP_ZOOM = 0.03;
/** Share of the swap, at its end, in which art that stays beneath fades away. */
const UNDER_FADE = 0.15;

/**
 * Backdrop swap (scene). Always the same direction, matching the drift: the old
 * art slides gently right while zooming in and fading out, the new art arrives
 * from the left and settles from a slight zoom as it fades in.
 *
 * Art giving way to another game's art (`under`) stays solid beneath it, so
 * only the two pictures take part and nothing behind them shows through.
 */
export function backdropSwap(
  _node: Element,
  { leaving, under = false }: { leaving: boolean; under?: boolean },
): TransitionConfig {
  const side = leaving ? 1 : -1;
  return {
    duration: duration.scene,
    easing: cubicOut,
    css: (t, u) =>
      // Under: solid until the very end, then gone in the last moment, so a
      // swap cut short by a quick move away never pops.
      `${under ? `z-index: 0; opacity: ${Math.min(1, t / UNDER_FADE)};` : `opacity: ${t};`} transform: translateX(${side * BACKDROP_SHIFT_PERCENT * u}%) scale(${1 + BACKDROP_ZOOM * u});`,
  };
}

const VIEW_ZOOM = 0.03;

/**
 * Switching views (scene): the leaving view fades out while shrinking slightly,
 * the arriving one fades in from a slight zoom, like stepping into it.
 */
export function viewSwap(_node: Element, { leaving }: { leaving: boolean }): TransitionConfig {
  const zoom = leaving ? -VIEW_ZOOM : VIEW_ZOOM;
  return {
    duration: duration.scene,
    easing: cubicOut,
    css: (t, u) => `opacity: ${t}; transform: scale(${1 + zoom * u});`,
  };
}

/** A line of text appearing (element): rises a little while fading in. */
export function textRise(_node: Element): TransitionConfig {
  return {
    duration: duration.element,
    easing: quintOut,
    css: (t, u) => `opacity: ${t}; transform: translateY(${u * 1.2}vh);`,
  };
}
