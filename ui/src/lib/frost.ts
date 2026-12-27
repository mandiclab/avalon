/** The size of a frosted copy; the screen stretches it, which softens it further. */
export const FROST = { width: 320, height: 180 };
/** Shrinking to this width first is the blur: what is smaller than a pixel here is gone. */
const SOFT = 40;
/** It is laid over itself this many times in a circle this wide (its pixels), so nothing square is left of that. */
const ROUND = 10;
const ROUND_BY = 5;

/**
 * Draws `image` out of focus on `canvas` (of the size FROST), its middle as it
 * fills a screen. Worked out once, so showing it, however large, costs the
 * graphics card no more than any picture.
 */
export function frost(image: HTMLImageElement, canvas: HTMLCanvasElement): void {
  const { width: across, height: down } = FROST;
  const soft = document.createElement("canvas");
  soft.width = SOFT;
  soft.height = (SOFT * down) / across;
  const small = soft.getContext("2d");
  const large = canvas.getContext("2d");
  if (!small || !large) return;
  small.imageSmoothingQuality = large.imageSmoothingQuality = "high";
  const scale = Math.min(image.naturalWidth / across, image.naturalHeight / down);
  const [width, height] = [across * scale, down * scale];
  const [x, y] = [(image.naturalWidth - width) / 2, (image.naturalHeight - height) / 2];
  small.drawImage(image, x, y, width, height, 0, 0, soft.width, soft.height);
  large.drawImage(soft, 0, 0, across, down);
  for (let i = 0; i < ROUND; i++) {
    const angle = (i / ROUND) * Math.PI * 2;
    // Each as much of the whole as all those before it.
    large.globalAlpha = 1 / (i + 2);
    large.drawImage(soft, Math.cos(angle) * ROUND_BY, Math.sin(angle) * ROUND_BY, across, down);
  }
  large.globalAlpha = 1;
}
