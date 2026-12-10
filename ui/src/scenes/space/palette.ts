// A body's colours: the colours its game is known by, up to four, each with
// its share. They come from the cover and the logo together, read as people
// see colour (OKLab): every pixel counts, but vivid ones count much more than
// greys, and the near-black of a dark background hardly at all, so a cover's
// character wins over its average. Pixels are gathered into groups of like
// colour (k-means) and the strongest groups become the palette, each kept as
// it is, only lifted out of the dark so every body glows. Reading takes a
// moment, so every palette found is kept (until the cover changes), and
// later starts have them at once.

import { imageSources } from "../../lib/api";
import { readPixels } from "../../lib/colors";
import type { Game } from "../../lib/types";

/** Colours in a palette. */
export const SWATCHES = 4;
/** A palette: SWATCHES × (r, g, b, share), each 0 to 1, the shares adding up to 1. */
export type Palette = Float32Array;

const KEY = "avalon.space.colors";
/** Earlier ways of reading the colours, kept under these keys: forgotten. */
for (const old of ["avalon.space.palettes", "avalon.space.hues"]) localStorage.removeItem(old);
const SAVE_DELAY_MS = 1000;
/** Covers read at the same time. */
const AT_ONCE = 4;

const COVER_SIZE = [36, 54] as const;
const LOGO_SIZE = [48, 24] as const;
/** The logo, all together, weighs this much against the whole cover. */
const LOGO_WEIGHT = 0.4;
/** Groups of like colour looked for, and rounds to settle them. */
const GROUPS = 7;
const ROUNDS = 12;
/** Hue and saturation count this much more than lightness in telling colours apart. */
const HUE_FACTOR = 1.6;
/** Groups nearer than this (in OKLab, hue weighed as above) are one colour. */
const SAME = 0.1;
/** A colour must carry at least this share to be part of the palette. */
const MIN_SHARE = 0.07;
/** How much a vivid pixel counts over a grey one: by its chroma, up to this. */
const VIVID_WEIGHT = 1.5;
const CHROMA_FULL = 0.12;
/** Lightness (OKLab) a colour is lifted to at least, so it glows. */
const LIGHT_FLOOR = 0.5;

/** For a cover that cannot be read, and until a palette is known: a pale blue-grey. */
export const NEUTRAL: Palette = toPalette([[0.74, 0.78, 0.86, 1]]);

interface Saved {
  /** The cover the palette was read from. */
  cover: string;
  colors: number[];
}

const saved: Record<string, Saved> = read();
let saving: ReturnType<typeof setTimeout> | undefined;

/** The palette already known for `game`, if any. */
export function knownPalette(game: Game): Palette | null {
  const entry = saved[game.id];
  return entry && entry.cover === coverOf(game) ? new Float32Array(entry.colors) : null;
}

/** Finds the palettes of `games` (a few at a time), calling `found` for each. Returns a function that stops. */
export function findPalettes(games: Game[], found: (game: Game, palette: Palette) => void): () => void {
  const queue = games.filter((game) => !knownPalette(game));
  let stopped = false;
  const next = async (): Promise<void> => {
    const game = queue.shift();
    if (!game || stopped) return;
    const [cover, logo] = await Promise.all([
      readPixels(imageSources(game.artwork.cover), ...COVER_SIZE),
      readPixels(imageSources(game.artwork.logo), ...LOGO_SIZE),
    ]);
    if (stopped) return;
    const palette = cover || logo ? fromPixels(cover, logo) : NEUTRAL;
    saved[game.id] = { cover: coverOf(game), colors: Array.from(palette, (value) => Math.round(value * 1000) / 1000) };
    save();
    found(game, palette);
    return next();
  };
  for (let i = 0; i < AT_ONCE; i++) next();
  return () => (stopped = true);
}

function coverOf(game: Game): string {
  return game.artwork.cover[0]?.value ?? "";
}

type Lab = [L: number, a: number, b: number];

/** The palette of a cover and a logo (either may be missing). */
function fromPixels(cover: Uint8ClampedArray | null, logo: Uint8ClampedArray | null): Palette {
  const colors: Lab[] = [];
  const weights: number[] = [];
  /** Adds a picture's pixels; returns what they weigh together, or scales them to weigh `total`. */
  const add = (data: Uint8ClampedArray | null, total?: number): number => {
    if (!data) return 0;
    const from = colors.length;
    let sum = 0;
    for (let i = 0; i < data.length; i += 4) {
      // Transparent pixels (of a logo) are not part of the picture.
      if (data[i + 3] < 128) continue;
      const lab = oklab(data[i] / 255, data[i + 1] / 255, data[i + 2] / 255);
      colors.push(lab);
      weights.push(salience(lab));
      sum += weights[weights.length - 1];
    }
    if (total !== undefined && sum > 0) for (let i = from; i < colors.length; i++) weights[i] *= total / sum;
    return sum;
  };
  const coverWeight = add(cover);
  add(logo, cover ? coverWeight * LOGO_WEIGHT : undefined);
  if (colors.length === 0) return NEUTRAL;

  const groups = group(colors, weights);
  const total = groups.reduce((sum, entry) => sum + entry.weight, 0);
  const kept = groups.filter((entry) => entry.weight / total >= MIN_SHARE).slice(0, SWATCHES);
  return toPalette(kept.map((entry) => [...glowing(entry.center), entry.weight]));
}

/** How much a pixel says about the game: vivid colours much, greys little, near-black hardly at all. */
function salience([L, a, b]: Lab): number {
  const chroma = Math.hypot(a, b);
  let weight = 0.15 + VIVID_WEIGHT * Math.min(chroma / CHROMA_FULL, 1);
  if (L < 0.25) weight *= 0.3;
  return weight;
}

/** Distance between two colours, hue and saturation weighed more than lightness. */
function distance(x: Lab, y: Lab): number {
  return Math.hypot(x[0] - y[0], (x[1] - y[1]) * HUE_FACTOR, (x[2] - y[2]) * HUE_FACTOR);
}

/**
 * Gathers the pixels into groups of like colour (weighted k-means), starting
 * from colours far apart, then joins groups too near to tell apart. The
 * heaviest group comes first.
 */
function group(colors: Lab[], weights: number[]): { center: Lab; weight: number }[] {
  // Starting centres: the heaviest pixel, then each time the one weighing most
  // for how far it is from every centre so far.
  const centers: Lab[] = [colors[weights.indexOf(Math.max(...weights))]];
  while (centers.length < Math.min(GROUPS, colors.length)) {
    let best = 0;
    let bestScore = -1;
    colors.forEach((color, i) => {
      const near = Math.min(...centers.map((center) => distance(color, center)));
      const score = weights[i] * near * near;
      if (score > bestScore) [best, bestScore] = [i, score];
    });
    if (bestScore <= 0) break;
    centers.push(colors[best]);
  }

  const owner = new Array<number>(colors.length).fill(0);
  let sums: { lab: Lab; weight: number }[] = [];
  for (let round = 0; round < ROUNDS; round++) {
    sums = centers.map(() => ({ lab: [0, 0, 0], weight: 0 }));
    colors.forEach((color, i) => {
      let nearest = 0;
      for (let c = 1; c < centers.length; c++) if (distance(color, centers[c]) < distance(color, centers[nearest])) nearest = c;
      owner[i] = nearest;
      const sum = sums[nearest];
      for (let k = 0; k < 3; k++) sum.lab[k] += color[k] * weights[i];
      sum.weight += weights[i];
    });
    sums.forEach((sum, c) => {
      if (sum.weight > 0) centers[c] = sum.lab.map((value) => value / sum.weight) as Lab;
    });
  }

  const groups = centers.map((center, c) => ({ center, weight: sums[c].weight })).filter((entry) => entry.weight > 0);
  groups.sort((x, y) => y.weight - x.weight);
  const joined: typeof groups = [];
  for (const entry of groups) {
    const near = joined.find((other) => distance(other.center, entry.center) < SAME);
    if (!near) joined.push({ ...entry });
    else {
      const weight = near.weight + entry.weight;
      near.center = near.center.map((value, k) => (value * near.weight + entry.center[k] * entry.weight) / weight) as Lab;
      near.weight = weight;
    }
  }
  return joined.sort((x, y) => y.weight - x.weight);
}

/** A palette from colours and their weights (shares are made to add up to 1). */
function toPalette(colors: number[][]): Palette {
  const palette = new Float32Array(SWATCHES * 4);
  const total = colors.reduce((sum, color) => sum + color[3], 0) || 1;
  colors.slice(0, SWATCHES).forEach(([r, g, b, weight], i) => palette.set([r, g, b, weight / total], i * 4));
  return palette;
}

/** The colour as it is, only lifted out of the dark so it glows; RGB from 0 to 1. */
function glowing([L, a, b]: Lab): [number, number, number] {
  // Dark colours come up to just under the floor, still in their order.
  const lightness = L >= LIGHT_FLOOR ? L : LIGHT_FLOOR * 0.8 + L * 0.2;
  // Less chroma until it fits in RGB, keeping its hue and lightness.
  let scale = 1;
  for (let step = 0; step < 12; step++) {
    const rgb = fromOklab([lightness, a * scale, b * scale]);
    if (rgb.every((value) => value >= -0.001 && value <= 1.001)) return rgb.map((value) => Math.min(Math.max(value, 0), 1)) as [number, number, number];
    scale *= 0.85;
  }
  return fromOklab([lightness, 0, 0]).map((value) => Math.min(Math.max(value, 0), 1)) as [number, number, number];
}

/** sRGB (0 to 1) to OKLab. */
function oklab(r: number, g: number, b: number): Lab {
  const linear = (c: number) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
  const [R, G, B] = [linear(r), linear(g), linear(b)];
  const l = Math.cbrt(0.4122214708 * R + 0.5363325363 * G + 0.0514459929 * B);
  const m = Math.cbrt(0.2119034982 * R + 0.6806995451 * G + 0.1073969566 * B);
  const s = Math.cbrt(0.0883024619 * R + 0.2817188376 * G + 0.6299787005 * B);
  return [
    0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  ];
}

/** OKLab to sRGB (0 to 1, may fall outside when the colour does not fit). */
function fromOklab([L, a, b]: Lab): [number, number, number] {
  const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
  const gamma = (c: number) => (c <= 0.0031308 ? 12.92 * c : 1.055 * Math.sign(c) * Math.abs(c) ** (1 / 2.4) - 0.055);
  return [
    gamma(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s),
    gamma(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s),
    gamma(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s),
  ];
}

function read(): Record<string, Saved> {
  try {
    return JSON.parse(localStorage.getItem(KEY) ?? "{}");
  } catch {
    return {};
  }
}

function save() {
  clearTimeout(saving);
  saving = setTimeout(() => localStorage.setItem(KEY, JSON.stringify(saved)), SAVE_DELAY_MS);
}
