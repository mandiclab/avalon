import { imageSources } from "./api";
import type { Game } from "./types";

// Each game's colour for its light in the theme. It starts from the most
// prominent vivid hue of the cover, then games whose hues are too close are
// pushed apart around the colour wheel, so no two lights look alike while each
// stays as near to its cover as it can.

/** For a cover that is (nearly) black and white; only the first such game keeps it. */
const NEUTRAL = "hsl(220 25% 88%)";

const SAMPLE_WIDTH = 24;
const SAMPLE_HEIGHT = 36;
const HUE_BINS = 24;
/** Below this (vividness of the winning hue per pixel) a cover counts as neutral. */
const MIN_VIVID_WEIGHT = 0.01;

/** A cover's hue in degrees, or "neutral" for a black and white cover. */
export type CoverHue = number | "neutral";

const cache = new Map<string, Promise<CoverHue | null>>();

/** The hue of the game's cover, or null when the cover cannot be read. */
export function coverHue(game: Game): Promise<CoverHue | null> {
  let found = cache.get(game.id);
  if (!found) {
    found = fromCover(imageSources(game.artwork.cover));
    cache.set(game.id, found);
  }
  return found;
}

/** Games' lights may not come closer than this on the colour wheel... */
const MAX_SEPARATION = 50;
/** ...shrinking as more games share the wheel. */
const WHEEL_SHARE = 0.9;
const SPREAD_ROUNDS = 200;

/**
 * Distinct CSS colours for games, given their cover hues (in a stable order).
 * Hues closer than the minimum separation are pushed apart evenly, both ways,
 * until every neighbour on the wheel is far enough.
 */
export function distinctColors(hues: [id: string, hue: CoverHue][]): Map<string, string> {
  const colors = new Map<string, string>();
  const neutral = hues.find(([, hue]) => hue === "neutral");
  if (neutral) colors.set(neutral[0], NEUTRAL);

  // Later black and white covers take a stable hue of their own.
  const lights = hues
    .filter(([id]) => id !== neutral?.[0])
    .map(([id, hue]) => ({ id, hue: hue === "neutral" ? stableHue(id) : hue }))
    .sort((a, b) => a.hue - b.hue);

  if (lights.length > 1) {
    const separation = Math.min(MAX_SEPARATION, (360 / lights.length) * WHEEL_SHARE);
    for (let round = 0; round < SPREAD_ROUNDS; round++) {
      let moved = false;
      for (let i = 0; i < lights.length; i++) {
        const a = lights[i];
        const b = lights[(i + 1) % lights.length];
        const gap = (b.hue - a.hue + 360) % 360;
        if (gap >= separation - 0.01) continue;
        const push = (separation - gap) / 2;
        a.hue = (a.hue - push + 360) % 360;
        b.hue = (b.hue + push) % 360;
        moved = true;
      }
      if (!moved) break;
      // Pushing may change who neighbours whom; keep the wheel in order.
      lights.sort((a, b) => a.hue - b.hue);
    }
  }

  // Same saturation and lightness for all, so only the hue tells them apart.
  for (const light of lights) colors.set(light.id, `hsl(${Math.round(light.hue)} 85% 64%)`);
  return colors;
}

function stableHue(id: string): number {
  let h = 0x811c9dc5;
  for (let i = 0; i < id.length; i++) h = Math.imul(h ^ id.charCodeAt(i), 0x01000193);
  return (h >>> 0) % 360;
}

async function fromCover(sources: string[]): Promise<CoverHue | null> {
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
function dominantHue(data: Uint8ClampedArray): CoverHue {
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
  if (weight[best] / total < MIN_VIVID_WEIGHT) return "neutral";
  const [r, g, b] = sums[best].map((sum) => sum / weight[best]);
  const max = Math.max(r, g, b);
  return hue(r, g, b, max, max - Math.min(r, g, b));
}

function hue(r: number, g: number, b: number, max: number, chroma: number): number {
  if (chroma === 0) return 0;
  const h = max === r ? ((g - b) / chroma) % 6 : max === g ? (b - r) / chroma + 2 : (r - g) / chroma + 4;
  return (h * 60 + 360) % 360;
}
