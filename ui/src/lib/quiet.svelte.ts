// The quiet screen: with nothing touched for a while everything goes but the
// scene, which travels slowly, with the clock and the player's own pictures
// (components/QuietScreen.svelte). Nothing on it ever stands still, so no
// picture stays in an OLED screen.

import { api } from "./api";
import { idleFor, sleepUntilTouched, touch } from "./input";
import { settings } from "./settings.svelte";
import { stage } from "./stage.svelte";
import type { GameId, Screenshot } from "./types";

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

export interface Picture {
  game: GameId;
  shot: Screenshot;
}

/** The player's pictures one after another, for ever: a game by chance, then one of its pictures, never the same game twice in a row. */
export async function picturesByChance(): Promise<() => Picture | null> {
  const all = (await api.pictures()).filter(({ screenshots }) => screenshots.length > 0);
  let before: GameId | null = null;
  return () => {
    const others = all.length > 1 ? all.filter(({ game }) => game !== before) : all;
    const chosen = any(others);
    if (!chosen) return null;
    before = chosen.game;
    return { game: chosen.game, shot: any(chosen.screenshots)! };
  };
}

const any = <T,>(list: T[]): T | undefined => list[Math.floor(Math.random() * list.length)];
