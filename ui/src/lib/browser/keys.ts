// The on-screen keyboard: what is on it, which key a thumb is over, and how
// the D-pad goes from key to key.

/** A key writes its letter, or does something. */
export type KeyCap = { text: string } | { does: "shift" | "symbols" | "left" | "space" | "right" | "erase" | "enter" };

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
  [{ does: "left" }, 1],
  [{ does: "space" }, 3],
  [{ does: "right" }, 1],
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

/** A place on the keyboard. `x` is the middle of its key, but going up and down it is kept: through the space bar and out again it is on the same column. */
export interface Spot {
  row: number;
  x: number;
}

export function keyAt(layout: Layout, { row, x }: Spot): PlacedKey {
  const keys = LAYOUTS[layout].filter((key) => key.row === row);
  return keys.find((key) => x >= key.x && x < key.x + key.width) ?? keys[keys.length - 1];
}

/** One key to a side, and round from one end of the row to the other. */
export function beside(layout: Layout, spot: Spot, by: 1 | -1): Spot {
  const key = keyAt(layout, spot);
  const x = (by < 0 ? key.x - 0.5 : key.x + key.width + 0.5) + COLUMNS;
  const next = keyAt(layout, { row: spot.row, x: x % COLUMNS });
  return { row: spot.row, x: next.x + next.width / 2 };
}

// Each thumb has a half of the keyboard: five keys by five, and rests on the
// middle one. A stick leaned all the way is over the outermost key.

export type Side = "left" | "right";
export const HALF = COLUMNS / 2;
export const REST: Record<Side, Spot> = { left: { row: 2, x: 2.5 }, right: { row: 2, x: 7.5 } };
/** Keys from the middle one to the outermost. */
export const REACH = 2;

/** Leaned as far as this counts as all the way: few sticks reach their very edge in every direction. */
const FULL_LEAN = 0.92;

/** How far from its rest a stick has its thumb, in keys. The stick goes round and the keys are a square: its corners are reached too. */
export function leaned(x: number, y: number, deadZone: number): { x: number; y: number } {
  const lean = Math.hypot(x, y);
  if (lean < deadZone) return { x: 0, y: 0 };
  const reach = (REACH * Math.min((lean - deadZone) / (FULL_LEAN - deadZone), 1)) / Math.max(Math.abs(x), Math.abs(y));
  return { x: x * reach, y: y * reach };
}

/** On the edge between two keys it stays with the one it was on. */
const HOLD = 0.12;
export const settle = (at: number, before: number): number => (Math.abs(at - before) < 0.5 + HOLD ? before : Math.round(at));
