// The cubes left of the Home tile: the places avalon has besides the games, as
// small squares in two rows, together as tall as a cover. What belongs to games
// (Library, Store) stands by Home, then what there is besides them (Media,
// Browser), and Settings at the very end. What the player pinned (pins.svelte.ts)
// comes between them and Home.

import type { WebApp } from "./browser/apps";
import type { Place } from "./components/PlaceIcon.svelte";
import { say } from "./lang";
import type { Pin } from "./pins.svelte";

export interface Cube {
  id: string;
  name: string;
  /** Where it stands: columns from the left, the upper row is 0. */
  col: number;
  row: number;
  /** Columns it takes. */
  span: number;
  /** A place of avalon's, by its icon. */
  place?: Place;
  /** Something pinned: an app, by its mark... */
  pin?: Pin;
  app?: WebApp;
  /** ...or a series, by a picture (its addresses, the best first) and how much of the episode was seen, 0 to 1. */
  picture?: string[];
  seen?: number;
}

/** One pinned, not yet put in its place. */
export type PinnedCube = Omit<Cube, "col" | "row"> & { pin: Pin };

/** Where the cursor is among them; of a wide one, the column it came to it in. */
export interface CubeStep {
  id: string;
  row: number;
  col: number;
}

/** The side of a cube and the gap between two (vh): two of them and the gap are as tall as a cover. */
export const SIDE = 14.2;
export const GAP = 1.6;

const place = (id: Place, name: string, col: number, row: number): Cube => ({ id, name, col, row, span: 1, place: id });

/** The place above Settings is free: up from there is the scene, as from the whole upper row. */
const PLACES: Cube[] = [
  place("settings", say.places.settings, 0, 1),
  place("media", say.places.media, 1, 0),
  place("browser", say.places.browser, 1, 1),
  place("library", say.places.library, 2, 0),
  place("store", say.places.store, 2, 1),
];

/** Asked for in Settings: on the free place, so nothing else moves. */
const TROPHIES = place("trophies", say.places.trophies, 0, 0);

const columns = (cubes: Cube[]) => Math.max(...cubes.map(({ col, span }) => col + span));

/** The cubes there are; those `pinned` (the wide ones first) stand in two rows too, one under the other. */
export function homeCubes(trophies: boolean, pinned: PinnedCube[]): Cube[] {
  const own = trophies ? [TROPHIES, ...PLACES] : PLACES;
  const from = columns(PLACES);
  const cubes = [...own];
  for (const pin of pinned) {
    let [col, row] = [from, 0];
    while (cubes.some((one) => one.row === row && one.col + one.span > col && one.col < col + pin.span)) [col, row] = row === 0 ? [col, 1] : [col + 1, 0];
    cubes.push({ ...pin, col, row });
  }
  return cubes;
}

const wide = (span: number) => span * (SIDE + GAP) - GAP;

/** How wide one is, and all of them together (vh). */
export const cubeWidth = ({ span }: Cube) => wide(span);
export const blockWidth = (cubes: Cube[]) => wide(columns(cubes));

/** How far one is from Home, 0 to 1 at the far end, the lower row half a cube further: the theme's colours go over that way (tileFill). */
export const farFromHome = (cubes: Cube[], { col, row }: Cube) => (columns(cubes) - col - (1 - row) / 2) / columns(cubes);

/** Where a direction goes from `from` (null: the Home tile, into `row`): a cube, "home" on the right, or null. */
export function step(cubes: Cube[], from: CubeStep | null, to: "left" | "right" | "up" | "down", row = 0): CubeStep | "home" | null {
  const find = (row: number, col: number): CubeStep | null => {
    const cube = cubes.find((one) => one.row === row && col >= one.col && col < one.col + one.span);
    return cube ? { id: cube.id, row, col } : null;
  };
  // A row may be shorter than the other one: sideways into its free place goes to the cube in that one.
  const either = (row: number, col: number) => find(row, col) ?? find(1 - row, col);
  if (from === null) return either(row, columns(cubes) - 1);
  const at = cubes.find(({ id }) => id === from.id)!;
  switch (to) {
    case "left":
      return either(at.row, at.col - 1);
    case "right":
      return find(at.row, at.col + at.span) ?? "home";
    default: {
      // From a wide one, the column it was come to in, or else whatever is there.
      const next = at.row + (to === "up" ? -1 : 1);
      return find(next, from.col) ?? Array.from({ length: at.span }, (_, i) => find(next, at.col + i)).find((there) => there !== null) ?? null;
    }
  }
}
