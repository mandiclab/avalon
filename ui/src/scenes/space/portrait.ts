// One game's body standing still, for outside the scene (a card of the feed):
// the same marble as in space, its own colours and its own swirl (the maths
// of renderer.ts's bodies), worked out once on the CPU, so it costs nothing
// to keep on screen.

import type { Game } from "../../lib/types";
import { findPalettes, knownPalette, type Palette } from "./palette";
import { hash } from "./random";

/** The picture's side (px), unless another is asked for. */
const SIDE = 288;
/** The body's radius, as a share of the picture's side: the rest is for its glow. */
export const BODY = 104 / 288;
/** As in renderer.ts. */
const BANDS = 1.3;
const SWIRL = 0.95;

/**
 * Draws `game`'s body on `canvas`, `side` px large, once its colours are known;
 * returns the function that stops looking for them.
 */
export function drawBody(canvas: HTMLCanvasElement, game: Game, side = SIDE): (() => void) | undefined {
  const known = knownPalette(game);
  if (known) draw(canvas, known, game, side);
  else return findPalettes([game], (_, palette) => draw(canvas, palette, game, side));
}

function draw(canvas: HTMLCanvasElement, palette: Palette, game: Game, SIZE: number): void {
  const RADIUS = SIZE * BODY;
  canvas.width = canvas.height = SIZE;
  const context = canvas.getContext("2d");
  if (!context) return;
  const seed = (hash(game.id) % 1000) / 1000;
  const spin = seed * Math.PI * 2;
  const [cs, sn] = [Math.cos(spin), Math.sin(spin)];
  const axis = unit([Math.cos(seed * 40), Math.sin(seed * 40), 0.6 * Math.cos(seed * 23)]);
  const gleams = unit([-0.4, 0.5, 0.77]);
  // Its glow takes its colours together, a little whiter.
  const light = [0, 1, 2].map((c) => {
    let sum = 0;
    for (let i = 0; i < palette.length; i += 4) sum += palette[i + c] * palette[i + 3];
    return sum * 0.7 + 0.3;
  });

  const image = context.createImageData(SIZE, SIZE);
  const { data } = image;
  const middle = SIZE / 2;
  for (let row = 0; row < SIZE; row++) {
    for (let column = 0; column < SIZE; column++) {
      const x = (column + 0.5 - middle) / RADIUS;
      const y = (middle - row - 0.5) / RADIUS;
      const r = Math.hypot(x, y);
      const at = (row * SIZE + column) * 4;
      const cover = Math.min(Math.max((1 - r) * RADIUS + 0.5, 0), 1);
      if (cover < 1) {
        const gone = (r - 1) / (middle / RADIUS - 1);
        const haze = 0.55 * Math.exp(-5 * Math.max(r - 1, 0)) * Math.max(1 - Math.max(gone, 0), 0) ** 2;
        for (let c = 0; c < 3; c++) data[at + c] = light[c] * 255;
        data[at + 3] = haze * 255;
        if (cover === 0) continue;
      }
      const nx = x / Math.max(r, 1);
      const ny = y / Math.max(r, 1);
      const nz = Math.sqrt(Math.max(1 - nx * nx - ny * ny, 0));
      const m: Point = [nx * cs + nz * sn, ny, nx * sn - nz * cs];
      const p: Point = [m[0] * 1.5 + seed * 173, m[1] * 1.5 + seed * 291, m[2] * 1.5 + seed * 97];
      const big = swirl(p);
      const small = swirl([p[0] * 2.4 + 4.1, p[1] * 2.4 + 4.1, p[2] * 2.4 + 4.1]);
      let along = seed * 7;
      for (let c = 0; c < 3; c++) along += (m[c] + SWIRL * (big[c] + 0.35 * small[c])) * axis[c] * BANDS;
      // The colour whose share of the band this is.
      let left = along - Math.floor(along);
      let swatch = 0;
      while (swatch < palette.length - 4 && left >= palette[swatch + 3]) {
        left -= palette[swatch + 3];
        swatch += 4;
      }
      if (palette[swatch + 3] === 0) swatch = 0;
      const shade = 0.7 + 0.3 * nz ** 0.6;
      const gleam = 0.55 * Math.max(nx * gleams[0] + ny * gleams[1] + nz * gleams[2], 0) ** 48;
      for (let c = 0; c < 3; c++) data[at + c] = (palette[swatch + c] * shade + gleam) * 255;
      data[at + 3] = Math.max(cover * 255, data[at + 3]);
    }
  }
  context.putImageData(image, 0, 0);
}

type Point = [x: number, y: number, z: number];

function unit(v: Point): Point {
  const length = Math.hypot(...v);
  return [v[0] / length, v[1] / length, v[2] / length];
}

const part = (value: number) => value - Math.floor(value);

function corner(x: number, y: number, z: number): number {
  const a = part(x * 0.3183099 + 0.1) * 17;
  const b = part(y * 0.3183099 + 0.1) * 17;
  const c = part(z * 0.3183099 + 0.1) * 17;
  return part(a * b * c * (a + b + c));
}

/** Smooth noise in space (value noise). */
function noise(x: number, y: number, z: number): number {
  const [ix, iy, iz] = [Math.floor(x), Math.floor(y), Math.floor(z)];
  const ease = (f: number) => f * f * (3 - 2 * f);
  const [fx, fy, fz] = [ease(x - ix), ease(y - iy), ease(z - iz)];
  const mix = (a: number, b: number, t: number) => a + (b - a) * t;
  const across = (dy: number, dz: number) => mix(corner(ix, iy + dy, iz + dz), corner(ix + 1, iy + dy, iz + dz), fx);
  return mix(mix(across(0, 0), across(1, 0), fy), mix(across(0, 1), across(1, 1), fy), fz);
}

function swirl([x, y, z]: Point): Point {
  return [noise(x, y, z) - 0.5, noise(x + 5.2, y + 1.3, z + 2.8) - 0.5, noise(x + 1.7, y + 9.2, z + 3.4) - 0.5];
}
