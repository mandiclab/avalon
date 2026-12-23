// The titles of the series being watched are looked for (crates/avalon-media/src/intros.rs) while
// nobody is doing anything: it reads the disk and takes a processor. It stops
// at the first touch, and goes on from there the next time.

import { api } from "../api";
import { idleFor } from "../input";

/** Nothing touched for this long (ms), nobody is there. It is only a few episodes at a time, so a short pause does. */
const NOBODY_MS = 40_000;
const LOOK_MS = 10_000;
const NOTICE_MS = 250;

/** Returns the function that ends it. */
export function watchIntros(): () => void {
  let timer = 0;
  let looking = false;

  const rest = () => {
    if (looking) api.mediaIntrosRest().catch(() => {});
    looking = false;
  };
  function wait() {
    if (!looking && idleFor() > NOBODY_MS) {
      looking = true;
      api.mediaIntros().catch(() => {});
    } else if (looking && idleFor() < LOOK_MS) {
      rest();
    }
    timer = window.setTimeout(wait, looking ? NOTICE_MS : LOOK_MS);
  }
  wait();
  return () => {
    clearTimeout(timer);
    rest();
  };
}
