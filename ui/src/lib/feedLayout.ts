// How the feed's cards lie: a grid of four columns with no holes in it, the
// first card large, some of the rest as wide as two. Which are, only depends
// on how many there are.

export interface Spot {
  column: number;
  row: number;
  columns: number;
  rows: number;
}

export const COLUMNS = 4;

const spot = (column: number, row: number, columns = 1, rows = 1): Spot => ({ column, row, columns, rows });

/** The first two rows: the large card, and beside it two, three or four others. */
const TOPS: Record<number, Spot[]> = {
  1: [spot(0, 0, 2, 2)],
  2: [spot(0, 0, 2, 2), spot(2, 0, 2, 2)],
  3: [spot(0, 0, 2, 2), spot(2, 0, 2), spot(2, 1, 2)],
  4: [spot(0, 0, 2, 2), spot(2, 0, 2), spot(2, 1), spot(3, 1)],
  5: [spot(0, 0, 2, 2), spot(2, 0), spot(3, 0), spot(2, 1), spot(3, 1)],
};

/** Where each of `count` cards lies. */
export function layOut(count: number): Spot[] {
  if (count === 0) return [];
  // Every row under the top is of three or four cards: as many are left for them as can be made up of those.
  const top = count <= 5 ? count : [5, 4, 3].find((top) => ![1, 2, 5].includes(count - top))!;
  const spots = [...TOPS[top]];
  let fours = (count - top) % 3;
  for (let row = 2, left = count - top; left > 0; row++) {
    const four = fours > 0 && (row % 2 === 1 || left === fours * 4);
    if (four) {
      spots.push(spot(0, row), spot(1, row), spot(2, row), spot(3, row));
      fours--;
    } else if (row % 4 < 2) spots.push(spot(0, row, 2), spot(2, row), spot(3, row));
    else spots.push(spot(0, row), spot(1, row), spot(2, row, 2));
    left -= four ? 4 : 3;
  }
  return spots;
}

/** Which card covers a place of the grid; -1 for none. */
export function cardAt(spots: Spot[], column: number, row: number): number {
  return spots.findIndex((s) => column >= s.column && column < s.column + s.columns && row >= s.row && row < s.row + s.rows);
}
