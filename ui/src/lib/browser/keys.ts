// The on-screen keyboard: what is on it, and how a cursor goes from key to key.

/** A key writes its letter, or does something. */
export type KeyCap = { text: string } | { does: "shift" | "symbols" | "space" | "erase" | "enter" };

export interface PlacedKey {
  cap: KeyCap;
  row: number;
  /** Its left edge and width, in keys. */
  x: number;
  width: number;
}

export const COLUMNS = 10;

const LETTERS = ["1234567890", "qwertyuiop", "asdfghjkl-", "zxcvbnm,.@"];
/** The Serbian letters are here too. */
const SYMBOLS = ["1234567890", "!?#&%+=*()", "šđčćž'\":;_", "/\\~$€<>[]|"];

const LAST_ROW: [KeyCap, number][] = [
  [{ does: "shift" }, 1],
  [{ does: "symbols" }, 1],
  [{ does: "space" }, 5],
  [{ does: "erase" }, 1],
  [{ does: "enter" }, 2],
];

function place(rows: string[]): PlacedKey[] {
  const keys = rows.flatMap((letters, row) => [...letters].map((text, x): PlacedKey => ({ cap: { text }, row, x, width: 1 })));
  let x = 0;
  for (const [cap, width] of LAST_ROW) {
    keys.push({ cap, row: rows.length, x, width });
    x += width;
  }
  return keys;
}

export const LAYOUTS = { letters: place(LETTERS), symbols: place(SYMBOLS) };
export type Layout = keyof typeof LAYOUTS;
export const ROWS = LETTERS.length + 1;

/** Where a cursor is. `x` is the middle of its key, but going up and down it is kept: through the space bar and out again it is on the same column. */
export interface Spot {
  row: number;
  x: number;
}

/** Under the thumbs, as hands rest on a keyboard. */
export const HOME: { left: Spot; right: Spot } = { left: { row: 2, x: 3.5 }, right: { row: 2, x: 6.5 } };

export function keyAt(layout: Layout, { row, x }: Spot): PlacedKey {
  const keys = LAYOUTS[layout].filter((key) => key.row === row);
  return keys.find((key) => x >= key.x && x < key.x + key.width) ?? keys[keys.length - 1];
}

/** One key further; the same spot at the edge. */
export function step(layout: Layout, spot: Spot, across: number, down: number): Spot {
  if (down !== 0) return { ...spot, row: Math.min(Math.max(spot.row + down, 0), ROWS - 1) };
  const key = keyAt(layout, spot);
  const x = across < 0 ? key.x - 0.5 : key.x + key.width + 0.5;
  if (x < 0 || x > COLUMNS) return spot;
  const next = keyAt(layout, { row: spot.row, x });
  return { row: spot.row, x: next.x + next.width / 2 };
}
