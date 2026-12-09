import { imageSources } from "./api";
import type { Game } from "./types";

// A game's own colour, taken from its cover: the most prominent vivid hue,
// brightened enough to glow on the dark theme. Used for the game's light in the
// theme, so each light can be told apart by the game it belongs to.

/** For covers that are (nearly) black and white. */
const NEUTRAL = "hsl(220 25% 86%)";

const SAMPLE_WIDTH = 24;
const SAMPLE_HEIGHT = 36;
const HUE_BINS = 24;
/** Below this (vividness of the winning hue per pixel) a cover counts as neutral. */
const MIN_VIVID_WEIGHT = 0.01;

const cache = new Map<string, Promise<string | null>>();

/** The game's colour as a CSS colour, or null when its cover cannot be read. */
export function gameColor(game: Game): Promise<string | null> {
  let color = cache.get(game.id);
  if (!color) {
    color = fromCover(imageSources(game.artwork.cover));
    cache.set(game.id, color);
  }
  return color;
}

async function fromCover(sources: string[]): Promise<string | null> {
  for (const src of sources) {
    try {
      const image = new Image();
      // Needed to read the pixels back from the canvas.
      image.crossOrigin = "anonymous";
      image.src = src;
      await image.decode();
      return dominantHue(pixels(image));
    } catch {
      // Missing, broken or unreadable: try the next candidate.
    }
  }
  return null;
}

function pixels(image: HTMLImageElement): Uint8ClampedArray {
  const canvas = new OffscreenCanvas(SAMPLE_WIDTH, SAMPLE_HEIGHT);
  const context = canvas.getContext("2d", { willReadFrequently: true })!;
  context.drawImage(image, 0, 0, SAMPLE_WIDTH, SAMPLE_HEIGHT);
  return context.getImageData(0, 0, SAMPLE_WIDTH, SAMPLE_HEIGHT).data;
}

/** Pixels vote for their hue, weighted by how vivid they are; the winning hue is averaged. */
function dominantHue(data: Uint8ClampedArray): string {
  const weight = new Float64Array(HUE_BINS);
  const sums = Array.from({ length: HUE_BINS }, () => [0, 0, 0]);
  let total = 0;

  for (let i = 0; i < data.length; i += 4) {
    const [r, g, b] = [data[i] / 255, data[i + 1] / 255, data[i + 2] / 255];
    const max = Math.max(r, g, b);
    const chroma = max - Math.min(r, g, b);
    const vivid = chroma * max;
    total += 1;
    if (chroma < 0.12 || max < 0.18) continue;
    const bin = Math.floor((hue(r, g, b, max, chroma) / 360) * HUE_BINS) % HUE_BINS;
    weight[bin] += vivid;
    sums[bin][0] += r * vivid;
    sums[bin][1] += g * vivid;
    sums[bin][2] += b * vivid;
  }

  const best = weight.indexOf(Math.max(...weight));
  if (weight[best] / total < MIN_VIVID_WEIGHT) return NEUTRAL;
  const [r, g, b] = sums[best].map((sum) => sum / weight[best]);
  const max = Math.max(r, g, b);
  const h = Math.round(hue(r, g, b, max, max - Math.min(r, g, b)));
  // Same brightness for every game, so only the hue tells them apart and the
  // light's strength stays free to show playtime.
  return `hsl(${h} 85% 64%)`;
}

function hue(r: number, g: number, b: number, max: number, chroma: number): number {
  if (chroma === 0) return 0;
  const h = max === r ? ((g - b) / chroma) % 6 : max === g ? (b - r) / chroma + 2 : (r - g) / chroma + 4;
  return (h * 60 + 360) % 360;
}
