// The quiet screen: with nothing touched for a while everything goes, and there
// is only what the user chose to see then (savers): at first the scene, which
// becomes a film of itself. Nothing in it ever stands still, so no picture stays
// in an OLED screen.

import { saverThere } from "../savers/brought.svelte";
import { idleFor, sleepUntilTouched, touch } from "./input";
import { settings } from "./settings.svelte";
import { stage } from "./stage.svelte";

/** Minutes until it comes, as Settings offers them; 0: never. */
export const QUIET_AFTER = [0, 2, 5, 10, 20];

/** Brings it once nothing was touched for as long as the user chose. Returns the function that ends it. */
export function watchQuiet(): () => void {
  if (!settings.quietAfter) return wake;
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
    stop = rest(wait);
  };
  wait();
  return () => {
    clearTimeout(timer);
    stop();
    wake();
  };
}

const wake = () => void (stage.journey = null);

/** Brings it now, until something is touched; `then` is called once it was. Returns the function that no longer waits for that. */
export function rest(then = () => {}): () => void {
  stage.journey = saverThere(settings.saver);
  return sleepUntilTouched(() => {
    wake();
    then();
  });
}
