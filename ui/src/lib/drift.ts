// The slow, endless drifts: a game's art from side to side, the theme's lights.
// They move so slowly that sixty small steps a second are as smooth as they can
// get, also on a screen that could draw 165. So they step sixty times a second,
// all on the same beat: the screen is drawn once for all of them, and the
// graphics card rests in between (a third of the work on a fast screen).

import { onPace, pace } from "./pace";

/** One beat of everything that moves calmly (ms): sixty a second, counted on the page's own clock. With the graphics on Low there are thirty (pace.ts). */
export const BEAT_MS = 1000 / 60;

export interface Drift {
  /** CSS transforms it goes between, there and back, for ever. */
  from: string;
  to: string;
  /** One way (ms). */
  duration: number;
  /** How it goes each way (a CSS easing curve). */
  easing: string;
  /** It stays where it is while nobody sees it. */
  paused?: boolean;
}

/** Svelte action: the element drifts for as long as it is there. */
export function drift(node: HTMLElement, options: Drift) {
  const { from, to, duration, easing } = options;
  const steps = () => `steps(${Math.round(duration / pace.beat)})`;
  const animation = node.animate([{ transform: from, easing }, { transform: to }], {
    duration,
    iterations: Infinity,
    direction: "alternate",
    easing: steps(),
  });
  const paced = onPace(() => animation.effect?.updateTiming({ easing: steps() }));
  const update = ({ paused = false }: Drift) => {
    if (paused) return animation.pause();
    animation.play();
    // Onto the beat (less than one step away, so nothing is seen to jump).
    animation.ready.then(
      () => {
        if (typeof animation.startTime === "number")
          animation.startTime = pace.grid + Math.round((animation.startTime - pace.grid) / pace.beat) * pace.beat;
      },
      () => {}, // Paused or gone before it began.
    );
  };
  update(options);
  return {
    update,
    destroy: () => {
      paced();
      animation.cancel();
    },
  };
}

/** A beat's frame is asked for this long before it (ms), as timers are not exact. */
export const EARLY_MS = 3;
/** The longest step of time (ms), so a pause never makes things jump. */
const MAX_STEP_MS = 100;

/**
 * For what is drawn anew as it drifts: calls `draw` at every `count`th beat,
 * in the same frame as all else on that beat, with the time since the last one
 * (ms). In between nothing runs. Returns the function that stops it.
 */
export function atBeats(count: number, draw: (passed: number) => void): () => void {
  const step = () => Math.max(BEAT_MS * count, pace.beat);
  const beatOf = (now: number) => Math.floor((now - pace.grid) / step());
  let last = performance.now();
  let timer = 0;
  let frame = 0;
  const next = () => (frame = requestAnimationFrame(tick));
  const wait = () => {
    const now = performance.now();
    timer = window.setTimeout(next, pace.grid + (beatOf(now) + 1) * step() - EARLY_MS - now);
  };
  const tick = (now: number) => {
    if (beatOf(now) === beatOf(last)) return void next();
    draw(Math.min(now - last, Math.max(MAX_STEP_MS, step())));
    last = now;
    wait();
  };
  wait();
  return () => {
    clearTimeout(timer);
    cancelAnimationFrame(frame);
  };
}
