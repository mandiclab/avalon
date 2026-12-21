// avalon's own theme without its scene, as one picture: the deep field in the
// theme's colour, its three large soft lights, and the night over them
// (Ambient.svelte). As layers of the page each of them was as large as the
// screen, and the graphics card laid them one over another anew for every frame
// of anything that moved in front. Drawn together they are one sheet, which
// hides whatever is under it. They are so soft that half the screen's sharpness
// shows all there is of them.

import { duration, easing } from "./motion";
import type { Theme } from "./themes";

const SHARPNESS = 0.5;

/** The lights, each on its own way and at its own pace: the main glow, a smaller and fainter one, and one low on the
    screen. From and to: how far from the middle of the screen (in its widths and heights), and how large. */
const LIGHTS = [
  { from: [-0.28, -0.22, 1], to: [0.14, -0.06, 1.15], pace: 1 },
  { from: [0.3, -0.18, 0.7], to: [0.06, 0.1, 0.85], pace: 1.3 },
  { from: [-0.1, 0.34, 0.8], to: [0.24, 0.26, 0.95], pace: 1.6 },
];
/** A light's radius at size 1, as a share of the screen's longer side. */
const RADIUS = 0.45;

/** How far along its way each light is, eased, there and back: animations of nothing, only asked where they are. */
const ways = LIGHTS.map(({ pace }) => {
  const timing = { duration: duration.ambient * pace, iterations: Infinity, direction: "alternate", easing: easing.inOut } as const;
  return new Animation(new KeyframeEffect(null, null, timing));
});

export interface Sky {
  /** The screen, in its own pixels. */
  width: number;
  height: number;
  /** The theme; while it changes, each one coming in over those before it, and how far it has come (0 to 1). */
  looks: { theme: Theme; share: number }[];
  /** How dark the night is (0 to 1). */
  night: number;
  /** How long the lights have drifted (ms). */
  time: number;
}

export function drawSky(canvas: HTMLCanvasElement, { width, height, looks, night, time }: Sky): void {
  const [w, h] = [Math.round(width * SHARPNESS), Math.round(height * SHARPNESS)];
  if (canvas.width !== w || canvas.height !== h) Object.assign(canvas, { width: w, height: h });
  // Nothing shows through it, so the graphics card leaves out what is under it.
  const context = canvas.getContext("2d", { alpha: false })!;

  /** Fills the square round the middle of a round glow of radius 1. */
  const glow = (reach: number, colours: readonly (readonly [number, string])[]) => {
    const gradient = context.createRadialGradient(0, 0, 0, 0, 0, 1);
    for (const [at, colour] of colours) gradient.addColorStop(at, colour);
    context.fillStyle = gradient;
    context.fillRect(-reach, -reach, reach * 2, reach * 2);
  };

  // The field: an ellipse of 120 % by 90 % of the screen, at 30 % 20 % of it.
  // A new one comes over the old one, so nothing dims on the way.
  context.setTransform(1.2 * w, 0, 0, 0.9 * h, 0.3 * w, 0.2 * h);
  for (const { theme: { field }, share } of looks) {
    context.globalAlpha = share;
    glow(2, [[0, field[0]], [0.55, field[1]], [1, field[2]]]);
  }
  LIGHTS.forEach(({ from, to }, i) => {
    ways[i].currentTime = time;
    const along = ways[i].effect!.getComputedTiming().progress ?? 0;
    const [x, y, size] = from.map((start, k) => start + (to[k] - start) * along);
    const radius = RADIUS * Math.max(w, h) * size;
    context.setTransform(radius, 0, 0, radius, (0.5 + x) * w, (0.5 + y) * h);
    looks.forEach(({ theme: { lights }, share }, at) => {
      // As much of it as those that came after leave.
      context.globalAlpha = looks.slice(at + 1).reduce((left, later) => left * (1 - later.share), share);
      glow(1, [[0, `rgb(${lights[i]})`], [1, `rgb(${lights[i].replace(/\/.*/, "/ 0")})`]]);
    });
  });
  context.globalAlpha = night;
  context.setTransform(1, 0, 0, 1, 0, 0);
  context.fillStyle = "#000";
  context.fillRect(0, 0, w, h);
  context.globalAlpha = 1;
}
