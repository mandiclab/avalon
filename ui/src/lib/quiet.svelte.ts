// The quiet screen: with nothing touched for a while everything goes, and there
// is only what the user chose to see then (savers): at first the scene, which
// becomes a film of itself. While the user's own songs play it is a picture of
// them. Nothing in it ever stands still, so no picture stays in an OLED screen.

import { untrack } from "svelte";
import { saverThere } from "../savers/brought.svelte";
import type { Saver } from "../savers/ids";
import { canHear } from "../savers/music/sound";
import { idleFor, sleepUntilTouched, touch } from "./input";
import { heard, media } from "./media.svelte";
import { settings } from "./settings.svelte";
import { stage } from "./stage.svelte";

/** Minutes until it comes, as Settings offers them; 0: never. */
export const QUIET_AFTER = [0, 2, 5, 10, 20];
/** Paused for this long (ms), the songs make way for what there is without them. */
const SONGS_STAY_MS = 30_000;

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
    stop = rest(undefined, wait);
  };
  wait();
  return () => {
    clearTimeout(timer);
    stop();
    wake();
  };
}

const wake = () => void (stage.journey = null);

/** The user's own songs play, or did a moment ago. */
let music = false;
/** What it shows was asked for: it stays, whatever plays. */
let asked = false;
const fitting = (): Saver => (music ? "music" : saverThere(settings.saver));

/** Brings it now, with what fits or what is asked for, until something is touched; `then` is called once it was. Returns the function that no longer waits for that. */
export function rest(what?: Saver, then = () => {}): () => void {
  asked = what !== undefined && what !== "music";
  stage.journey = what ?? fitting();
  return sleepUntilTouched(() => {
    wake();
    then();
  });
}

/** The user's own songs play and are to be seen. The music of the games never is. */
export const songsShow = (): boolean => canHear && settings.songPicture !== "none" && media.own && heard(media.now);

/** Keeps the quiet screen in step with the songs. Called in an effect. */
export function watchSongPicture(): (() => void) | void {
  const follow = (plays: boolean) => {
    music = plays;
    untrack(() => stage.journey && !asked && (stage.journey = fitting()));
  };
  if (songsShow()) return follow(true);
  const gone = setTimeout(() => follow(false), settings.songPicture === "none" ? 0 : SONGS_STAY_MS);
  return () => clearTimeout(gone);
}
