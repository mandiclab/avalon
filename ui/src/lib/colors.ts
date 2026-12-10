import { imageSources } from "./api";
import type { Game } from "./types";

// Each game's colour for its light in the theme. It comes from the game's logo
// (the colour people know a game by: Vice City pink, Red Dead red), or from the
// cover when the logo is black and white or missing. Games whose hues are too
// close are nudged apart a little around the wheel, never far from their own
// colour; those still too close are told apart by brightness instead.

/** For a cover that is (nearly) black and white; only the first such game keeps it. */
const NEUTRAL = "hsl(220 25% 88%)";

const SAMPLE_WIDTH = 24;
const SAMPLE_HEIGHT = 36;
const LOGO_WIDTH = 48;
const LOGO_HEIGHT = 24;
const HUE_BINS = 24;
/** Below this (vividness of the winning hue per pixel) a cover counts as neutral. */
const MIN_VIVID_WEIGHT = 0.01;

/** A cover's hue in degrees, or "neutral" for a black and white cover. */
export type CoverHue = number | "neutral";

const cache = new Map<string, Promise<CoverHue | null>>();

/** The game's hue, from its logo or else its cover, or null when neither can be read. */
export function coverHue(game: Game): Promise<CoverHue | null> {
  let found = cache.get(game.id);
  if (!found) {
    found = gameHue(game);
    cache.set(game.id, found);
  }
  return found;
}

async function gameHue(game: Game): Promise<CoverHue | null> {
  const logo = await fromImage(imageSources(game.artwork.logo), LOGO_WIDTH, LOGO_HEIGHT);
  if (typeof logo === "number") return logo;
  return (await fromImage(imageSources(game.artwork.cover), SAMPLE_WIDTH, SAMPLE_HEIGHT)) ?? logo;
}

/** Games' lights should not come closer than this on the colour wheel... */
const MAX_SEPARATION = 50;
/** ...shrinking as more games share the wheel. */
const WHEEL_SHARE = 0.9;
const SPREAD_ROUNDS = 200;
/** No light moves further than this from its game's own hue. */
const MAX_SHIFT = 8;
/** Lightness for lights still close in hue, in turn: normal, lighter, deeper... */
const LIGHTNESS = [64, 80, 50, 72, 57];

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
    .map(([id, hue]) => {
      const own = hue === "neutral" ? stableHue(id) : hue;
      return { id, own, hue: own };
    })
    .sort((a, b) => a.hue - b.hue);
  const separation = Math.min(MAX_SEPARATION, (360 / Math.max(lights.length, 1)) * WHEEL_SHARE);

  if (lights.length > 1) {
    for (let round = 0; round < SPREAD_ROUNDS; round++) {
      let moved = false;
      for (let i = 0; i < lights.length; i++) {
        const a = lights[i];
        const b = lights[(i + 1) % lights.length];
        const gap = (b.hue - a.hue + 360) % 360;
        if (gap >= separation - 0.01) continue;
        const push = (separation - gap) / 2;
        const nextA = near(a.own, (a.hue - push + 360) % 360);
        const nextB = near(b.own, (b.hue + push) % 360);
        if (nextA !== a.hue || nextB !== b.hue) moved = true;
        a.hue = nextA;
        b.hue = nextB;
      }
      if (!moved) break;
      // Pushing may change who neighbours whom; keep the wheel in order.
      lights.sort((a, b) => a.hue - b.hue);
    }
  }

  // Runs of lights still closer than the separation take turns in brightness.
  let step = 0;
  lights.forEach((light, i) => {
    const before = lights[(i - 1 + lights.length) % lights.length];
    const close = i > 0 && (light.hue - before.hue + 360) % 360 < separation - 0.01;
    step = close ? step + 1 : 0;
    const lightness = LIGHTNESS[step % LIGHTNESS.length];
    colors.set(light.id, `hsl(${Math.round(light.hue)} 85% ${lightness}%)`);
  });
  return colors;
}

/** `hue`, held within MAX_SHIFT degrees of `own` around the wheel. */
function near(own: number, hue: number): number {
  const offset = ((hue - own + 540) % 360) - 180;
  const held = Math.max(-MAX_SHIFT, Math.min(MAX_SHIFT, offset));
  return (own + held + 360) % 360;
}

function stableHue(id: string): number {
  let h = 0x811c9dc5;
  for (let i = 0; i < id.length; i++) h = Math.imul(h ^ id.charCodeAt(i), 0x01000193);
  return (h >>> 0) % 360;
}

async function fromImage(sources: string[], width: number, height: number): Promise<CoverHue | null> {
  const data = await readPixels(sources, width, height);
  return data && dominantHue(data);
}

/** The RGBA pixels of the first of `sources` that loads, scaled to `width` × `height`, or null when none does. */
export async function readPixels(sources: string[], width: number, height: number): Promise<Uint8ClampedArray | null> {
  for (const src of sources) {
    try {
      const image = new Image();
      // Needed to read the pixels back from the canvas.
      image.crossOrigin = "anonymous";
      image.src = src;
      await image.decode();
      return pixels(image, width, height);
    } catch {
      // Missing, broken or unreadable: try the next candidate.
    }
  }
  return null;
}

function pixels(image: HTMLImageElement, width: number, height: number): Uint8ClampedArray {
  const canvas = new OffscreenCanvas(width, height);
  const context = canvas.getContext("2d", { willReadFrequently: true })!;
  context.drawImage(image, 0, 0, width, height);
  return context.getImageData(0, 0, width, height).data;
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
    // Transparent logo pixels are not part of the picture.
    if (data[i + 3] < 128) continue;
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
