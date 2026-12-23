// Shelf themes: the look of a shelf pinned on Home. A shelf without one shows
// plain covers. One theme is avalon's own; addons bring more (src/addons).
// A theme only says what things look like and where they are; avalon draws
// them (GameCase, ShelfScene).

import { say } from "./lang";

/** A box a game stands in, every length in millimetres. It opens like a book, on its left. */
export interface Case {
  width: number;
  height: number;
  depth: number;
  /** Its height on the shelf, 1 being that of a plain cover. */
  size: number;
  /** How far its corners are rounded where it opens, away from the spine. */
  round: number;
  /** The colour it is moulded in (CSS): seen where no picture covers it. */
  plastic: string;
  /** Where the game's cover lies on the front: left, top, width, height. */
  art: readonly [number, number, number, number];
  /** Pictures (URLs): over the cover, on the spine, inside the lid, under the disc. */
  front: string | null;
  spine: string | null;
  lid: string | null;
  tray: string | null;
  /** The game's name down the spine. */
  title: SpineTitle | null;
  disc: Disc | null;
}

export interface SpineTitle {
  top: number;
  length: number;
  ink: string;
  /** Its size, unless the name is too long for that; null: by the box's depth. */
  size: number | null;
  /** CSS; null: avalon's own. */
  font: string | null;
  weight: number | null;
}

export interface Disc {
  diameter: number;
  /** Its middle in the tray, from the top left. */
  center: readonly [number, number];
  /** Printed under `face`: the game's art with its logo, or the logo alone. */
  print: "art" | "logo";
  face: string | null;
}

export interface ShelfTheme {
  id: string;
  name: string;
  /** A page that fills the screen behind the shelf (URL). */
  scene: string | null;
  /** How strongly the chosen game's own art shows over the scene, 0 to 1. */
  art: number;
  /** A picture that names the shelf (URL). */
  mark: string | null;
  case: Case | null;
}

/** avalon's own: a plain dark box, for games from anywhere. */
const CASES: ShelfTheme = {
  id: "avalon/cases",
  name: say.shelves.cases,
  scene: null,
  art: 1,
  mark: null,
  case: {
    width: 129,
    height: 190,
    depth: 15,
    size: 1,
    round: 2,
    plastic: "#101114",
    art: [2, 2, 125, 186],
    front: null,
    spine: null,
    lid: null,
    tray: null,
    title: { top: 14, length: 162, ink: "#f4f4f5", size: null, font: null, weight: null },
    disc: { diameter: 118, center: [64.5, 95], print: "art", face: null },
  },
};

/** The themes addons bring, by the addon's id. */
const brought = $state<Record<string, ShelfTheme[]>>({});

/** An addon's themes, for as long as it is switched on; none takes them back. */
export function bringThemes(source: string, themes: ShelfTheme[]): void {
  if (themes.length > 0) brought[source] = themes;
  else delete brought[source];
}

/** Every theme a shelf can wear now. */
export const shelfThemes = (): ShelfTheme[] => [CASES, ...Object.values(brought).flat()];

/** The theme with this id; null (plain covers) for none, or one whose addon is off. */
export const shelfTheme = (id: string | null): ShelfTheme | null =>
  id === null ? null : (shelfThemes().find((theme) => theme.id === id) ?? null);

/** A case's depth, what is seen of it standing spine out, as the same share. */
export const caseDepth = (box: Case): number => (box.size * box.depth) / box.height;

/** A case's width on the shelf, as a share of a plain cover's height. */
export const caseWidth = (box: Case): number => (box.size * box.width) / box.height;
