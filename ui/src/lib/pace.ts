// How often avalon draws. High: as smooth as it was made, sixty pictures a
// second. Low, for a weak computer: thirty, all of them as large and as sharp.
// Nothing that moves knows of it. On Low
//  - what moves by CSS goes in steps: every `var(--motion-…) var(--ease-…)` has
//    a stepped curve beside it (put there by vite.config.ts), which exists only then;
//  - so does what is sent to the compositor from here (`Element.animate`, which
//    is how Svelte's transitions run too);
//  - what is drawn frame by frame gets half of the frames (`requestAnimationFrame`);
//  - presses are answered on the beat (`onBeat`), and all steps fall on it.
// Between two beats the compositor has nothing new, so it draws nothing.

import { duration, easing } from "./motion";

export type Graphics = "high" | "low";

const BEAT_MS = { high: 1000 / 60, low: 1000 / 30 };
/** Longer than this it only ever creeps: even steps will do. */
const LONG_MS = 10_000;
/** A frame is asked for this long before its beat (ms), as timers are not exact. */
const EARLY_MS = 3;
/** Frames of a common screen are this far apart or more (ms). A beat this near to one would fall now before it, now after. */
const SLOW_SCREEN_MS = 12;
const TOO_NEAR_MS = 1.5;

/** `beat`: from one beat to the next (ms); `grid`: when one of them was, on the page's clock. */
export const pace = { graphics: "high" as Graphics, beat: BEAT_MS.high, grid: 0 };
const listeners = new Set<() => void>();
/** Calls `then` whenever the pace or its grid changes. Returns the function that ends that. */
export function onPace(then: () => void): () => void {
  listeners.add(then);
  return () => listeners.delete(then);
}
/** The last beat before `at`. */
const beatBefore = (at: number) => pace.grid + Math.floor((at - pace.grid) / pace.beat) * pace.beat;

/** Pairs of a duration and a curve found in the styles (vite.config.ts): ["scene", "scene"], ["900ms", "glide"]... */
declare const __PACES__: [string, string][];

const curves = new Map<string, string>();
/** The curve `along` over `ms`, in steps of a beat of Low. */
function stepped(along: string, ms: number): string {
  if (ms > LONG_MS) return along === "linear" ? `steps(${Math.round(ms / BEAT_MS.low)})` : along;
  const key = `${along} ${ms}`;
  const known = curves.get(key);
  if (known) return known;
  // The browser itself says how far along the curve is.
  const effect = new KeyframeEffect(null, null, { duration: ms, easing: along, fill: "both" });
  const probe = new Animation(effect);
  const points: string[] = [];
  let share = 0;
  // Each step shows where it will be by its end, so a press is seen to be answered at once.
  for (let from = 0; from < ms; from += BEAT_MS.low) {
    const at = `${(from / ms) * 100}%`;
    probe.currentTime = Math.min(from + BEAT_MS.low, ms);
    if (from > 0) points.push(`${share} ${at}`);
    share = Number((effect.getComputedTiming().progress ?? 1).toFixed(4));
    points.push(`${share} ${at}`);
  }
  const curve = `linear(${points.join(", ")}, 1 100%)`;
  curves.set(key, curve);
  return curve;
}

const animate = Element.prototype.animate;
Element.prototype.animate = function (keyframes, options) {
  if (pace.graphics === "high" || !options) return animate.call(this, keyframes, options);
  const timing = typeof options === "number" ? { duration: options } : options;
  const ms = Number(timing.duration);
  const along = timing.easing ?? "linear";
  // Too short to step, or stepping on its own (drift.ts).
  if (!(ms > BEAT_MS.low) || along.startsWith("steps")) return animate.call(this, keyframes, options);
  askToAlign();
  return animate.call(this, keyframes, { ...timing, easing: stepped(along, ms) });
};

/** Those whose steps are on the beat already. */
let aligned = new WeakSet<Animation>();
/** Whatever has begun to move since the last time sets off from a beat. */
function align() {
  for (const animation of document.getAnimations()) {
    if (aligned.has(animation) || animation.playState !== "running") continue;
    aligned.add(animation);
    animation.startTime = beatBefore(Number(animation.startTime ?? document.timeline.currentTime));
  }
}

const frame = window.requestAnimationFrame.bind(window);
const cancel = window.cancelAnimationFrame.bind(window);
/** On Low: who waits for the next beat, under numbers no real frame has. */
const waiting = new Map<number, FrameRequestCallback>();
let number = 0;
let armed = false;
let last = -Infinity;
/** From one frame of the screen to the next (ms); 0 until it is known. */
let apart = 0;

/** Finds out the screen's own pace: the middle one of a few frames in a row. */
function measure() {
  apart = 0;
  const gaps: number[] = [];
  let before = 0;
  const next = (now: number) => {
    if (before) gaps.push(now - before);
    before = now;
    if (gaps.length < 9) return void frame(next);
    apart = gaps.sort((a, b) => a - b)[4];
  };
  frame(next);
}
// Maybe on another screen now.
window.addEventListener("resize", () => pace.graphics === "low" && measure());

function run(now: number) {
  if (beatBefore(now) <= last) return void frame(run);
  armed = false;
  last = now;
  // A beat right on a frame moves to between two.
  const late = apart && (now - beatBefore(now)) % apart;
  if (apart > SLOW_SCREEN_MS && apart < pace.beat && (late < TOO_NEAR_MS || late > apart - TOO_NEAR_MS)) {
    pace.grid += late - apart / 2;
    aligned = new WeakSet();
    listeners.forEach((then) => then());
  }
  for (const [id, then] of [...waiting]) {
    // One before it may have called it off.
    if (!waiting.delete(id)) continue;
    try {
      then(now);
    } catch (error) {
      reportError(error);
    }
  }
  // Once the page shows what came of it, still within this frame.
  Promise.resolve().then(() => Promise.resolve()).then(align);
}

window.requestAnimationFrame = (then) => {
  if (pace.graphics === "high") return frame(then);
  waiting.set(--number, then);
  if (!armed) {
    armed = true;
    const wait = beatBefore(last) + pace.beat - EARLY_MS - performance.now();
    if (wait > 1) setTimeout(() => frame(run), wait);
    else frame(run);
  }
  return number;
};
window.cancelAnimationFrame = (id) => (id < 0 ? void waiting.delete(id) : cancel(id));

// What began to move by itself is found at the next beat.
let asked = false;
function askToAlign() {
  if (pace.graphics === "high" || asked) return;
  asked = true;
  requestAnimationFrame(() => (asked = false));
}
for (const began of ["transitionrun", "animationstart"]) document.addEventListener(began, askToAlign, true);

/** A press is answered: at once, or on Low at the next beat, with all else that moves. */
export function onBeat(answer: () => void): void {
  if (pace.graphics === "high" || document.visibilityState !== "visible") answer();
  else requestAnimationFrame(answer);
}

export function setPace(graphics: Graphics): void {
  if (graphics === pace.graphics) return;
  Object.assign(pace, { graphics, beat: BEAT_MS[graphics], grid: 0 });
  aligned = new WeakSet();
  if (graphics === "low") measure();
  const { style } = document.documentElement;
  const names: Record<string, string> = Object.fromEntries(Object.entries(easing).map(([name, curve]) => [name === "inOut" ? "in-out" : name, curve]));
  for (const [lasts, along] of __PACES__) {
    const ms = lasts in duration ? duration[lasts as keyof typeof duration] : parseFloat(lasts);
    if (graphics === "high") style.removeProperty(`--step-${lasts}-${along}`);
    else if (names[along]) style.setProperty(`--step-${lasts}-${along}`, stepped(names[along], ms));
  }
  listeners.forEach((then) => then());
}
