// The quiet screen: with nothing touched for a while everything goes but the
// scene, which becomes a film of itself (scenes/space/film.ts). Nothing in it
// ever stands still, so no picture stays in an OLED screen.

import { idleFor, sleepUntilTouched, touch } from "./input";
import { settings } from "./settings.svelte";
import { stage } from "./stage.svelte";

/** Minutes until it comes, as Settings offers them; 0: never. */
export const QUIET_AFTER = [0, 2, 5, 10, 20];

/** Brings it once nothing was touched for as long as the user chose. Returns the function that ends it. */
export function watchQuiet(): () => void {
  if (!settings.quietAfter) return () => {};
  // What came before (a game, another window) was no rest.
  touch();
  const after = settings.quietAfter * 60_000;
  let timer = 0;
  let stop = () => {};
  const wait = () => {
    const left = after - idleFor();
    if (left > 0) {
      timer = window.setTimeout(wait, left);
      return;
    }
    stage.journey = true;
    stop = sleepUntilTouched(() => {
      stage.journey = false;
      wait();
    });
  };
  wait();
  return () => {
    clearTimeout(timer);
    stop();
    stage.journey = false;
  };
}
