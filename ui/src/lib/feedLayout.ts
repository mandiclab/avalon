// How the feed's cards lie: a grid with no holes in it, a large card first and
// two beside it, then rows of three, or of two with one twice as wide. Which,
// only depends on how many there are.

export interface Spot {
  column: number;
  row: number;
  columns: number;
  rows: number;
}

/** Each card is at least two of these wide, so a row can be halved too. */
export const COLUMNS = 6;
const [SMALL, HALF, WIDE] = [2, 3, 4];

const spot = (column: number, row: number, columns = SMALL, rows = 1): Spot => ({ column, row, columns, rows });

/** Where each of `count` cards lies. */
export function layOut(count: number): Spot[] {
  if (count === 0) return [];
  if (count === 1) return [spot(0, 0, WIDE, 2)];
  if (count === 2) return [spot(0, 0, HALF, 2), spot(HALF, 0, HALF, 2)];
  // One under a large card and its two would be alone in its row.
  if (count === 4) return [...pair(0, "left"), ...pair(1, "right")];
  const spots = [spot(0, 0, WIDE, 2), spot(WIDE, 0), spot(WIDE, 1)];
  const left = count - spots.length;
  const pairs = (3 - (left % 3)) % 3;
  const threes = (left - 2 * pairs) / 3;
  let row = 2;
  // Across from the large card first, and a second one as the last row.
  if (pairs > 0) spots.push(...pair(row++, "right"));
  for (let i = 0; i < threes; i++, row++) spots.push(spot(0, row), spot(SMALL, row), spot(2 * SMALL, row));
  if (pairs > 1) spots.push(...pair(row, "left"));
  return spots;
}

/** A row of two, the wide one on this side. */
const pair = (row: number, side: "left" | "right"): Spot[] =>
  side === "left" ? [spot(0, row, WIDE), spot(WIDE, row)] : [spot(0, row), spot(SMALL, row, WIDE)];

/** Which card covers a place of the grid; -1 for none. */
export function cardAt(spots: Spot[], column: number, row: number): number {
  return spots.findIndex((s) => column >= s.column && column < s.column + s.columns && row >= s.row && row < s.row + s.rows);
}
