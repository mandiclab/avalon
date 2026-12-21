// All there is behind another screen as one picture (Ambient.svelte): the sky,
// the scene out of focus and the shade over them. Each of those is as large as
// the screen, and laid one over another anew for every frame of whatever
// scrolls in front they were most of the graphics card's work. The picture is
// what is on screen already, so nothing is seen to change when it takes their
// place, and from then on the scene moves in it.

/** The darkness between the theme and every screen but Home (App.svelte). */
export const SHADE = "rgb(6 8 16 / 0.3)";

/** Tells who copies from the picture (TopVeil.svelte) that there is a new one in it. */
export const DRAWN = "drawn";

/**
 * With a `scene` the picture is as large as that: out of focus it is small,
 * and nothing in it is any sharper. Without one it is `width` by `height`, the
 * screen in its own pixels.
 */
export function drawSheet(canvas: HTMLCanvasElement, width: number, height: number, sky: HTMLCanvasElement, scene: HTMLCanvasElement | null): void {
  if (scene) ({ width, height } = scene);
  if (canvas.width !== width || canvas.height !== height) Object.assign(canvas, { width, height });
  // Nothing shows through it, so the graphics card leaves out what is under it.
  const context = canvas.getContext("2d", { alpha: false })!;
  context.drawImage(sky, 0, 0, width, height);
  if (scene) context.drawImage(scene, 0, 0);
  context.fillStyle = SHADE;
  context.fillRect(0, 0, width, height);
  canvas.dispatchEvent(new Event(DRAWN));
}
