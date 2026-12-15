// How quickly the view catches up with focus: the remaining distance halves
// about every 70 ms. Short enough to feel connected to the button, long enough
// to glide instead of jump.
const HALF_LIFE_MS = 70;
/** After this many halvings what is left is less than a pixel of a whole screen. */
const HALVINGS = 12;
const DURATION_MS = HALF_LIFE_MS * HALVINGS;
/** How much of the way is behind it, `elapsed` ms after it set off. */
const covered = (elapsed: number) => Math.min((1 - 2 ** (-elapsed / HALF_LIFE_MS)) / (1 - 2 ** -HALVINGS), 1);
/** The same curve for the compositor, drawn through points 12 ms apart. */
const POINTS = Math.round(DURATION_MS / 12);
const EASING = `linear(${Array.from({ length: POINTS + 1 }, (_, i) => covered((i / POINTS) * DURATION_MS).toFixed(4)).join(", ")})`;

export interface Glider {
  /** Glides until `top` (px down the sheet) is at the top of the screen; the first time it is simply there. */
  to: (top: number) => void;
  stop: () => void;
}

/**
 * Scrolls `sheet` (a tall element with `will-change: transform`) with one
 * continuous glide: a new target while moving carries on from where it is, so
 * fast or held presses scroll as one smooth move.
 *
 * The compositor moves it, not the page: whatever avalon is busy with, the
 * scroll never waits for it, and nothing is laid out or painted on the way.
 */
export function glide(sheet: HTMLElement): Glider {
  let from = 0;
  let target: number | null = null;
  let animation: Animation | undefined;

  const position = () => {
    if (target === null) return 0;
    const elapsed = animation?.playState === "running" ? Number(animation.currentTime ?? 0) : DURATION_MS;
    return from + (target - from) * covered(elapsed);
  };

  return {
    to(top) {
      const next = Math.round(top);
      if (next === target) return;
      from = target === null ? next : position();
      target = next;
      animation?.cancel();
      sheet.style.transform = `translateY(${-next}px)`;
      if (from === next) return;
      animation = sheet.animate([{ transform: `translateY(${-from}px)` }, { transform: `translateY(${-next}px)` }], {
        duration: DURATION_MS,
        easing: EASING,
      });
      // It set off now, not whenever its first frame is ready: no pause between two.
      animation.startTime = document.timeline.currentTime;
    },
    stop: () => animation?.cancel(),
  };
}
