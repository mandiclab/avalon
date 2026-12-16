// The slow, endless drifts: a game's art from side to side, the theme's lights.
// They move so slowly that sixty small steps a second are as smooth as they can
// get, also on a screen that could draw 165. So they step sixty times a second,
// all on the same beat: the screen is drawn once for all of them, and the
// graphics card rests in between (a third of the work on a fast screen).

/** One beat of everything that moves calmly (ms): sixty a second, counted on the page's own clock. */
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
  const animation = node.animate([{ transform: from, easing }, { transform: to }], {
    duration,
    iterations: Infinity,
    direction: "alternate",
    easing: `steps(${Math.round(duration / BEAT_MS)})`,
  });
  const update = ({ paused = false }: Drift) => {
    if (paused) return animation.pause();
    animation.play();
    // Onto the beat (less than one step away, so nothing is seen to jump).
    animation.ready.then(
      () => {
        if (typeof animation.startTime === "number")
          animation.startTime = Math.round(animation.startTime / BEAT_MS) * BEAT_MS;
      },
      () => {}, // Paused or gone before it began.
    );
  };
  update(options);
  return { update, destroy: () => animation.cancel() };
}
