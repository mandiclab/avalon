// The theme at rest behind another screen, as one picture (Ambient.svelte):
// the field, its three lights, the night, the scene out of focus and the shade
// over them. Each of those is as large as the screen, and laid one over another
// anew for every frame of whatever scrolls in front they were most of the
// graphics card's work. The picture is what is on screen already, so nothing is
// seen to change when it takes their place.

import type { Theme } from "./themes";

/** The darkness between the theme and every screen but Home (App.svelte). */
export const SHADE = "rgb(6 8 16 / 0.3)";

interface Parts {
  /** The screen (CSS px). */
  width: number;
  height: number;
  theme: Theme;
  /** The elements of the lights: where each has drifted to. */
  lights: HTMLElement[];
  scene: HTMLCanvasElement | null;
  /** How dark the night is (0 to 1). */
  night: number;
}

export function drawStill(canvas: HTMLCanvasElement, { width, height, theme, lights, scene, night }: Parts): void {
  const dpr = window.devicePixelRatio || 1;
  canvas.width = Math.round(width * dpr);
  canvas.height = Math.round(height * dpr);
  // Nothing shows through it, so the graphics card leaves out what is under it.
  const context = canvas.getContext("2d", { alpha: false })!;

  /** Fills the square round 0, 0 with a round glow of this radius. */
  const glow = (radius: number, colours: readonly (readonly [number, string])[], reach = radius) => {
    const gradient = context.createRadialGradient(0, 0, 0, 0, 0, radius);
    for (const [at, colour] of colours) gradient.addColorStop(at, colour);
    context.fillStyle = gradient;
    context.fillRect(-reach, -reach, reach * 2, reach * 2);
  };
  const cover = (colour: string) => {
    context.setTransform(1, 0, 0, 1, 0, 0);
    context.fillStyle = colour;
    context.fillRect(0, 0, canvas.width, canvas.height);
  };

  // The same gradients as in Ambient.svelte: the field is an ellipse of 120 % by 90 % of the screen, at 30 % 20 % of it...
  context.setTransform(1.2 * width * dpr, 0, 0, 0.9 * height * dpr, 0.3 * width * dpr, 0.2 * height * dpr);
  glow(1, [[0, theme.field[0]], [0.55, theme.field[1]], [1, theme.field[2]]], 2);
  // ...and a light a circle in the middle, 90 % of the longer side across, from where it has drifted.
  lights.forEach((light, i) => {
    context.setTransform(dpr, 0, 0, dpr, (width / 2) * dpr, (height / 2) * dpr);
    const { a, b, c, d, e, f } = new DOMMatrix(getComputedStyle(light).transform);
    context.transform(a, b, c, d, e, f);
    glow(0.45 * Math.max(width, height), [[0, `rgb(${theme.lights[i]})`], [1, `rgb(${theme.lights[i].replace(/\/.*/, "/ 0")})`]]);
  });
  cover(`rgb(0 0 0 / ${night})`);
  if (scene) context.drawImage(scene, 0, 0);
  cover(SHADE);
}
