// The controller as a television's remote, for a page made to be gone through
// with one (YouTube on TV): it has no cursor, and moves by itself from thing to
// thing. B goes back within the page, and out of it from its first screen (the
// page then asks to be closed); held, it leaves from anywhere.

import { cue } from "../audio";
import type { Hands, PadButton, Stick } from "../input";
import { page, type NamedKey } from "./page";

const KEYS: Partial<Record<PadButton, NamedKey>> = {
  up: "ArrowUp",
  down: "ArrowDown",
  left: "ArrowLeft",
  right: "ArrowRight",
  a: "Enter",
};
const TILT = 0.55;
const STICK_DELAY_MS = 420;
/** What the page keeps up with, sliding its rows. */
const REPEAT_MS = 130;
const HOLD_MS = 700;

interface Asks {
  leave: () => void;
  menu: () => void;
  search: () => void;
  /** A little on in the film (1), or back (-1). */
  seek: (way: 1 | -1) => void;
}

export function remote(asks: Asks): Pick<Hands, "press" | "release" | "sticks"> {
  let moved = 0;
  let backSince = 0;
  let leant: NamedKey | null = null;
  let due = 0;

  return {
    press(button, again) {
      const now = performance.now();
      const key = KEYS[button];
      if (key === "Enter") {
        // Held down it stays down: the page has menus of its own for that.
        if (!again) page.key(key, true);
        return;
      }
      if (key) {
        if (again && now - moved < REPEAT_MS) return;
        moved = now;
        return page.key(key, true);
      }
      if (button === "b") {
        // Not until it is let go: held, it leaves what plays there playing.
        if (!again) backSince = now;
        else if (backSince && now - backSince > HOLD_MS) {
          backSince = 0;
          asks.leave();
        }
        return;
      }
      if (again) return;
      if (button === "x") page.tap("MediaPlayPause");
      else if (button === "lb" || button === "rb") asks.seek(button === "lb" ? -1 : 1);
      else if (button === "y") asks.search();
      else if (button === "menu") asks.menu();
      else if (button === "view") return;
      else cue("bump");
    },

    release(button) {
      const key = KEYS[button];
      if (key) page.key(key, false);
      else if (button === "b" && backSince) {
        backSince = 0;
        page.tap("Escape");
      }
    },

    sticks({ x, y }: Stick) {
      const across = Math.abs(x) > Math.abs(y);
      const tilt = across ? x : y;
      const key = Math.abs(tilt) < TILT ? null : across ? (tilt < 0 ? "ArrowLeft" : "ArrowRight") : tilt < 0 ? "ArrowUp" : "ArrowDown";
      const now = performance.now();
      if (key !== leant) {
        leant = key;
        due = now + STICK_DELAY_MS;
      } else if (key && now >= due) due = now + REPEAT_MS;
      else return;
      if (key) page.tap(key);
    },
  };
}
