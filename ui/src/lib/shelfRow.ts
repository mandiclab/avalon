// How what stands on one shelf of Home lies along it: each game in a box of
// its own size, or as a plain cover. Compact, the boxes stand spines out and
// the one that faces you takes more room; a shelf with a plain cover on it
// shows the front of everything. All lengths are in vh, from the first game.

import { GAP } from "./cubes";
import { caseDepth, caseWidth, type Case } from "./shelfThemes.svelte";

/** The height of a cover on Home. */
export const COVER_VH = 30;
const COVER_WIDTH = (COVER_VH * 2) / 3;
/** Between two spines. */
export const SPINE_GAP = 0.2;
/** Room before the box that faces you; turned, it leaves as much after itself. */
export const FACING_ROOM = 1.6;
/** Lengths that are the same but for how they were added up. */
const SAME = 1e-6;

/** What it takes with its front shown. */
export const frontWidth = (box: Case | null): number => (box ? caseWidth(box) * COVER_VH : COVER_WIDTH);
/** How far those after a box stand aside once it faces you. */
export const opening = (box: Case | null): number => (box ? (caseWidth(box) - caseDepth(box)) * COVER_VH + FACING_ROOM : 0);

export interface ShelfRow {
  /** What each stands in; null: a plain cover. */
  boxes: (Case | null)[];
  /** Spines out. */
  compact: boolean;
  /** Where each begins, none of them facing you; last, where one more would. */
  starts: number[];
}

export function shelfRow(boxes: (Case | null)[], spines: boolean): ShelfRow {
  const compact = spines && boxes.length > 0 && boxes.every((box) => box !== null);
  const starts = [0];
  for (const box of boxes) {
    starts.push(starts[starts.length - 1] + (compact && box ? caseDepth(box) * COVER_VH + SPINE_GAP : frontWidth(box) + GAP));
  }
  return { boxes, compact, starts };
}

/** How long it is with `open` of its boxes facing someone. */
export function lengthOf({ boxes, compact, starts }: ShelfRow, open: number[]): number {
  const all = starts[boxes.length];
  return compact ? all + open.reduce((sum, column) => sum + opening(boxes[column] ?? null), 0) : all - GAP;
}

/** The one at `across`: the last that begins there or before. */
export function columnAt({ starts }: ShelfRow, across: number): number {
  const after = starts.findIndex((start) => start > across + SAME);
  return Math.max((after === -1 ? starts.length : after) - 1, 0);
}

/**
 * The first of a compact shelf's that is seen, in a room this wide, with the
 * one at `column` near the middle and `facing` of them open. The room is that
 * beside the widest box there, so the shelf slides as evenly past any of them.
 */
export function firstSeen({ boxes, starts }: ShelfRow, column: number, room: number, facing: number): number {
  const beside = room - Math.max(0, ...boxes.map(opening)) * facing;
  const last = boxes.length - 1;
  const from = (enough: (start: number) => boolean) => {
    const at = starts.findIndex(enough);
    return at === -1 ? last : Math.min(at, last);
  };
  const middle = from((start) => starts[Math.max(column, 0)] - start <= beside / 2 + SAME);
  const end = from((start) => starts[boxes.length] - start <= beside + SAME);
  return Math.max(Math.min(middle, end), 0);
}
