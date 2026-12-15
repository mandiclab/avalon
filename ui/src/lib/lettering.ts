// How wide words are, for writing them as large as their room allows.

const widths = new Map<string, number>();
let pen: CanvasRenderingContext2D | null = null;

/** The width of `words` in that font, as a share of its size. */
export function writtenWidth(words: string, font: string, weight: number): number {
  const key = `${weight} ${font} ${words}`;
  let width = widths.get(key);
  if (width === undefined) {
    pen ??= document.createElement("canvas").getContext("2d");
    if (!pen) return 0;
    pen.font = `${weight} 100px ${font}`;
    // A hair more, so rounding never cuts a name that fits.
    width = (pen.measureText(words).width / 100) * 1.01;
    widths.set(key, width);
  }
  return width;
}
