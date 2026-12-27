// Avalon's motion system: every animation in the app uses one of these
// templates, so the whole interface moves the same way. Agreed values are
// recorded in dogovori.md; change them here, nowhere else.
//
// The same tokens are exposed to CSS as custom properties (see applyMotionTokens):
//   var(--motion-scene), var(--motion-element), var(--motion-micro),
//   var(--motion-kindle), var(--motion-pan), var(--motion-ambient), var(--motion-twinkle), var(--motion-press), var(--motion-glide), var(--motion-page), var(--motion-level),
//   var(--motion-wake), var(--motion-lightUp), var(--motion-arrive), var(--motion-sleep), var(--ease-out), var(--ease-in-out),
//   var(--motion-descent), var(--ease-scene), var(--ease-drift), var(--ease-glide), var(--ease-descent),
//   var(--ease-page), var(--ease-leave).

import { cubicInOut, cubicOut, quartOut, quintOut, sineInOut } from "svelte/easing";
import type { TransitionConfig } from "svelte/transition";

/** Durations in milliseconds. */
export const duration = {
  /** Whole-screen changes: backdrop swap. */
  scene: 650,
  /** The home row stepping down to make way for the scene (exploring), and leaving the screen. */
  descent: 1400,
  /** Entering and leaving a screen (Library, Settings...): snappy, it answers a press. */
  screen: 320,
  /** The scene going out of focus behind another screen, and back into it: it goes on softly after the screen is there. */
  soften: 700,
  /** A game's page opening: its cover grows into place as the scene darkens (closing is a fifth faster). */
  page: 420,
  /** Down into a game's page: the art frosts over and the rows rise (back up is a fifth faster). */
  level: 480,
  /** One element changing: focus, shelf scroll, title. */
  element: 280,
  /** Rearranging: a game carried along the row and its neighbours making room. */
  glide: 450,
  /** A tile pressed in and released: adding or removing a game. */
  press: 380,
  /** Small property changes: outline color, dimming. */
  micro: 160,
  /** A new game's light coming on in the theme. */
  kindle: 1800,
  /** One leg of the slow backdrop drift. */
  pan: 30_000,
  /** One leg of the theme's drifting lights (the slowest light takes 1.6x). */
  ambient: 40_000,
  /** One twinkle of a game's light in the theme (each light varies it). */
  twinkle: 4000,
  /**
   * avalon waking up, from the moment its name starts to go: the theme's scene
   * lights up while "Welcome back" greets you, and the home screen arrives over
   * the end.
   */
  wake: 2800,
  /** Within waking, the scene coming up to full light (in space: the whole system, already in place). */
  lightUp: 1500,
  /** The home screen arriving over the end of waking (and the row pushing the scene up into its place). */
  arrive: 600,
  /** avalon going away: the scene goes out, the reverse of waking (in space the whole system fades out). */
  sleep: 1250,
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
  /** Something happening rather than an answer to a press: it gathers itself,
      moves, and settles. Same curve as `cubicInOut`. */
  descent: "cubic-bezier(0.65, 0, 0.35, 1)",
  /** A game's page: what the eye follows sets off at once and settles softly. */
  page: "cubic-bezier(0.2, 0.8, 0.2, 1)",
  /** What makes way for it: gone quietly, without drawing the eye. */
  leave: "cubic-bezier(0.4, 0, 0.2, 1)",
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
  root.style.setProperty("--ease-descent", easing.descent);
  root.style.setProperty("--ease-page", easing.page);
  root.style.setProperty("--ease-leave", easing.leave);
}

/** For `animate:flip` while rearranging; matches `--motion-glide` and `--ease-glide`. */
export const glide = { duration: duration.glide, easing: quartOut };

/**
 * The icon of a chosen tile showing what its place is for: it gathers itself,
 * moves and settles; when the cursor leaves it answers at once and lands
 * softly. For icons drawn anew for every frame (PlaceIcon).
 */
export const living = {
  show: { duration: 1000, easing: cubicInOut },
  rest: { duration: 900, easing: quartOut },
};

const BACKDROP_SHIFT_PERCENT = 2;
const BACKDROP_ZOOM = 0.03;

/**
 * Backdrop swap (scene). Always the same direction, matching the drift: new art
 * arrives from the left and settles from a slight zoom as it fades in over the
 * old art, which stays solid beneath it. Art giving way to the theme slides
 * gently right while zooming in and fading out. Art already covered by newer
 * art (`covered`) leaves at once: it cannot be seen.
 */
export function backdropSwap(
  _node: Element,
  { leaving, covered = false }: { leaving: boolean; covered?: boolean },
): TransitionConfig {
  const side = leaving ? 1 : -1;
  return {
    duration: covered ? 0 : duration.scene,
    easing: cubicOut,
    css: (t, u) =>
      `opacity: ${t}; transform: translateX(${side * BACKDROP_SHIFT_PERCENT * u}%) scale(${1 + BACKDROP_ZOOM * u});`,
  };
}

const VIEW_ZOOM = 0.03;

/**
 * Switching views (screen): the leaving view fades out while shrinking slightly,
 * the arriving one fades in from a slight zoom, like stepping into it. The
 * leaving view clears in half the time: Home is mostly see-through, so a view
 * fading out beneath it would linger like a ghost and make leaving feel slow.
 */
export function viewSwap(_node: Element, { leaving }: { leaving: boolean }): TransitionConfig {
  const zoom = leaving ? -VIEW_ZOOM : VIEW_ZOOM;
  return {
    duration: leaving ? duration.screen / 2 : duration.screen,
    easing: cubicOut,
    css: (t, u) => `opacity: ${t}; transform: scale(${1 + zoom * u});`,
  };
}

const there = new WeakSet<Element>();

/**
 * What is written into, and what it is written with, coming over the screen
 * (scene): it rises the last bit of the way (`by`, a CSS length) as it fades in,
 * and goes the same way in half the time (screen). For `transition:`, so one
 * that is closed while still coming turns back from where it is.
 */
export function surface(node: Element, { by }: { by: string }): TransitionConfig {
  const leaving = there.has(node);
  there.add(node);
  return {
    duration: leaving ? duration.screen : duration.scene,
    easing: leaving ? cubicInOut : cubicOut,
    css: (t, u) => `opacity: ${t}; transform: translateY(calc(${by} * ${u}));`,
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

/**
 * From one picture to the next as a lens does it. The soft copy of the one
 * coming melts over the one before (glide) while that goes out of focus, and on
 * it the picture itself comes into focus (soften).
 */
export function focusPull(node: Element, { of }: { of: "soft" | "sharp" }): TransitionConfig {
  const leaving = there.has(node);
  there.add(node);
  return {
    duration: of === "soft" ? duration.glide : leaving ? duration.screen : duration.soften,
    easing: of === "soft" || leaving ? sineInOut : cubicInOut,
    css: (t) => `opacity: ${t};`,
  };
}
