// The colour a cover lights the room with: of its hues the one there is most
// of, the vivid ones before the dull, made as bright as a light is.

import { readPixels } from "../colors";

export type Colour = [number, number, number];

/** avalon's own, for a song without a picture. */
export const PLAIN: Colour = [104, 152, 240];

const SIDE = 48;
const HUES = 18;
/** As bright as its brightest part gets, and how much of it is its own colour. */
const BRIGHT = 246;
const OWN = 0.86;
/** With less colour than this it is a black and white picture. */
const LEAST = 6;

const known = new Map<string, Promise<Colour>>();

export function lightOf(pictures: string[]): Promise<Colour> {
  const key = pictures.join(" ");
  let colour = known.get(key);
  if (!colour) {
    colour = readPixels(pictures, SIDE, SIDE).then((pixels) => (pixels && brightest(pixels)) ?? PLAIN);
    known.set(key, colour);
  }
  return colour;
}

function brightest(pixels: Uint8ClampedArray): Colour | null {
  const bins = Array.from({ length: HUES }, () => ({ weight: 0, sum: [0, 0, 0] }));
  for (let i = 0; i < pixels.length; i += 4) {
    const colour = [pixels[i], pixels[i + 1], pixels[i + 2]];
    const max = Math.max(...colour);
    const chroma = max - Math.min(...colour);
    if (max === 0 || chroma === 0) continue;
    const [r, g, b] = colour;
    const sixth = max === r ? ((g - b) / chroma + 6) % 6 : max === g ? (b - r) / chroma + 2 : (r - g) / chroma + 4;
    const weight = (chroma / max) ** 2 * (max / 255) ** 1.3;
    const bin = bins[Math.floor((sixth / 6) * HUES) % HUES];
    bin.weight += weight;
    colour.forEach((part, k) => (bin.sum[k] += part * weight));
  }
  const best = bins.reduce((one, other) => (other.weight > one.weight ? other : one));
  if (best.weight < LEAST) return null;
  const colour = best.sum.map((sum) => sum / best.weight);
  const scale = BRIGHT / Math.max(...colour);
  return colour.map((part) => Math.round(part * scale * OWN + BRIGHT * (1 - OWN))) as Colour;
}
