// What the views tell the theme about the screen, so its scene can use all
// the room that is free, stay clear of what is on top, and wake up and go
// away with avalon.

import type { Game } from "./types";

export interface ShelfArea {
  /** Top edge of the home row (title included), in px from the top of the screen. */
  top: number;
  /** Right end of the row's last tile, in px from the left of the screen. */
  right: number;
  /** How the row moves there: the motion template it uses (see motion.ts). */
  motion: "scene" | "descent";
}

/**
 * Where avalon is in waking up and going away: the boot screen with the name
 * ("booting"), the scene lighting up as the name goes ("waking"), running
 * ("on"), or going away: leaving avalon ("exit") or shutting the computer
 * down ("shutdown").
 */
export type Power = "booting" | "waking" | "on" | "exit" | "shutdown";

/**
 * How the scene looks behind the screen in front: as it is ("clear", on Home),
 * out of focus ("soft", behind games and pictures), or not at all ("plain":
 * only the theme's colours, behind what is set or read).
 */
export type Look = "clear" | "soft" | "plain";

/** What a shelf's scene is told of a game: nothing that says which it is. */
export interface SceneGame {
  hours: number;
  /** Every achievement unlocked. */
  perfect: boolean;
}

export const stage = $state<{
  shelf: ShelfArea | null;
  /** The row has stepped down so the scene can be explored. */
  exploring: boolean;
  /** Exploring began by looking for this game: the scene goes to it and stays with it until something is steered. */
  find: string | null;
  /** The game chosen on the home row, once its art shows; null otherwise. */
  game: Game | null;
  /** That art is whole on the screen and hides all that is behind it. */
  artShows: boolean;
  /** What the cursor is on in the home row right now (a game id or a tile id); null elsewhere. */
  focus: string | null;
  /** The game whose page is open, if one is: its cover is on the page, not in the view. */
  page: string | null;
  /** The game starting, if one is: only the scene shows (and its game glows stronger). */
  starting: string | null;
  /** A game is starting, or avalon has stepped aside for it (or for the store): no music plays. */
  quiet: boolean;
  /** Nobody sees avalon: it has stepped aside, or its window is hidden or wholly covered. Everything rests. */
  away: boolean;
  /** Something covers the whole scene (a menu, the black at the end), or it has come to rest behind another screen. */
  covered: boolean;
  look: Look;
  /** It has got there, behind another screen, and does not move until that is left. */
  settled: boolean;
  /** All there is behind such a screen as one picture, once it has settled (Ambient.svelte); null while it moves. */
  still: HTMLCanvasElement | null;
  /** The scene of the chosen shelf's theme (a page's URL), over avalon's own; null for none. */
  scene: string | null;
  /** For a scene that shows them: the games of the shelf it stands behind, in order, and which one the cursor is on
      (-1: none). They keep the scene they are for, so one on its way out is never told of the next shelf. */
  sceneGames: { scene: string; games: SceneGame[]; chosen: number } | null;
  /** That scene is there (or coming in): it covers avalon's own. */
  sceneShows: boolean;
  /** Nothing of avalon's theme is seen: avalon is away, the theme is covered, or a game's art or a shelf's scene is whole in front of it. */
  resting: boolean;
  /** The scene lights up as avalon wakes and goes out as it goes away. */
  power: Power;
}>({ shelf: null, exploring: false, find: null, game: null, artShows: false, focus: null, page: null, starting: null, quiet: false, away: false, covered: false, look: "clear", settled: false, still: null, scene: null, sceneGames: null, sceneShows: false, resting: false, power: "booting" });
