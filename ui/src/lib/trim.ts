// Where a picture's drawing really is: logos often come with empty room
// round them, more in some than in others, so the same frame shows them at
// very different sizes. Read once per picture.

/** The drawn part of a picture, as shares (0 to 1) of its width and height, and its own width over height. */
export interface Drawn {
  x: number;
  y: number;
  width: number;
  height: number;
  aspect: number;
  /** Share (0 to 1) of the drawing that is dark, and would be lost on a dark picture. */
  dark: number;
}

/** The picture is read this small (its long side, in pixels): plenty to find the edges. */
const READ = 256;
/** A pixel at least this opaque (0 to 255) is part of the drawing. */
const SOLID = 24;
/** A colour whose brightest part (0 to 255) is under this is dark. */
const DARK = 70;

const known = new Map<string, Promise<Drawn | null>>();

/** The drawn part of the picture at `src`, or null when it cannot be read. */
export function drawnPart(src: string): Promise<Drawn | null> {
  let drawn = known.get(src);
  if (!drawn) {
    drawn = read(src).catch(() => null);
    known.set(src, drawn);
  }
  return drawn;
}

async function read(src: string): Promise<Drawn | null> {
  const image = new Image();
  // Needed to read the pixels back from the canvas.
  image.crossOrigin = "anonymous";
  image.src = src;
  await image.decode();
  const { naturalWidth: w, naturalHeight: h } = image;
  if (!w || !h) return null;
  const scale = Math.min(READ / Math.max(w, h), 1);
  const width = Math.max(1, Math.round(w * scale));
  const height = Math.max(1, Math.round(h * scale));
  const context = new OffscreenCanvas(width, height).getContext("2d", { willReadFrequently: true })!;
  context.drawImage(image, 0, 0, width, height);
  const data = context.getImageData(0, 0, width, height).data;

  let [left, top, right, bottom] = [width, height, -1, -1];
  let [all, dark] = [0, 0];
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const at = (y * width + x) * 4;
      if (data[at + 3] < SOLID) continue;
      all++;
      if (Math.max(data[at], data[at + 1], data[at + 2]) < DARK) dark++;
      if (x < left) left = x;
      if (x > right) right = x;
      if (y < top) top = y;
      if (y > bottom) bottom = y;
    }
  }
  if (right < 0) return null;
  const drawn = {
    x: left / width,
    y: top / height,
    width: (right + 1 - left) / width,
    height: (bottom + 1 - top) / height,
  };
  return { ...drawn, aspect: (drawn.width * w) / (drawn.height * h), dark: dark / all };
}
