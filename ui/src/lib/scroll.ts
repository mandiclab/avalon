import { layoutBox } from "./navigation";

// How quickly the view catches up with focus: the remaining distance halves
// about every 70 ms. Short enough to feel connected to the button, long enough
// to glide instead of jump.
const HALF_LIFE_MS = 70;

/**
 * Keeps the focused item centred in `scroller` with a continuous glide. Unlike
 * repeated `scrollIntoView({ behavior: "smooth" })`, a new target while moving
 * does not restart the motion, so fast or held presses scroll as one smooth move.
 */
export function centreFollower(scroller: HTMLElement): { follow: (item: HTMLElement) => void; stop: () => void } {
  let target = scroller.scrollTop;
  let position = target;
  let frame = 0;
  let last = 0;

  const step = (now: number) => {
    const elapsed = last ? now - last : 16;
    last = now;
    position += (target - position) * (1 - 2 ** (-elapsed / HALF_LIFE_MS));
    if (Math.abs(target - position) < 0.5) position = target;
    scroller.scrollTop = position;
    frame = position === target ? 0 : requestAnimationFrame(step);
  };

  return {
    follow(item) {
      // The item's centre in the scroller's content, independent of the current scroll.
      const scrollerTop = layoutBox(scroller).y - scroller.offsetHeight / 2;
      const centre = layoutBox(item).y - scrollerTop;
      const max = scroller.scrollHeight - scroller.clientHeight;
      target = Math.min(Math.max(centre - scroller.clientHeight / 2, 0), max);
      if (!frame) {
        position = scroller.scrollTop;
        last = 0;
        frame = requestAnimationFrame(step);
      }
    },
    stop: () => cancelAnimationFrame(frame),
  };
}
