<script lang="ts" module>
  const SIZE = 64;

  const luminance = (r: number, g: number, b: number) => (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;
  /** White, black and the greys between. */
  const isGrey = (r: number, g: number, b: number) => Math.max(r, g, b) - Math.min(r, g, b) < 40;
  const ramp = (from: number, to: number, value: number) => Math.min(Math.max((value - from) / (to - from), 0), 1);

  /** How far apart two colours are for the eye, 0 to 1: the same mark still, or something drawn on it. */
  function apart(one: number[], other: number[]): number {
    const [r, g, b] = one;
    const [R, G, B] = other;
    const light = Math.abs(luminance(r, g, b) - luminance(R, G, B));
    return isGrey(r, g, b) === isGrey(R, G, B) ? ramp(0.3, 0.5, light) : ramp(0.1, 0.25, light);
  }

  /** The colour there is most of. */
  function most(pixels: Uint8ClampedArray): number[] {
    const found = new Map<number, { count: number; sum: number[] }>();
    for (let i = 0; i < pixels.length; i += 4) {
      if (pixels[i + 3] < 128) continue;
      const [r, g, b] = [pixels[i], pixels[i + 1], pixels[i + 2]];
      const key = ((r >> 5) << 6) | ((g >> 5) << 3) | (b >> 5);
      const at = found.get(key) ?? { count: 0, sum: [0, 0, 0] };
      at.count++;
      at.sum = [at.sum[0] + r, at.sum[1] + g, at.sum[2] + b];
      found.set(key, at);
    }
    const { count, sum } = [...found.values()].reduce((a, b) => (b.count > a.count ? b : a), { count: 1, sum: [0, 0, 0] });
    return sum.map((all) => all / count);
  }

  /**
   * Makes a picture of an icon into a white mark. One that fills its square is
   * a sign on a ground: the sign alone is left. Any other is a mark in a colour,
   * and what is drawn on it in another is cut out of it. Returns where the mark
   * is; null: nothing would be seen.
   */
  function whiten(picture: ImageData): { x: number; y: number; side: number } | null {
    const pixels = picture.data;
    const corners = [0, SIZE - 1, SIZE * (SIZE - 1), SIZE * SIZE - 1].map((at) => at * 4);
    const filled = corners.every((at) => pixels[at + 3] > 200);
    const ground = most(pixels);
    let seen = 0;
    let [left, top, right, bottom] = [SIZE, SIZE, 0, 0];
    for (let i = 0; i < pixels.length; i += 4) {
      const drawn = apart([pixels[i], pixels[i + 1], pixels[i + 2]], ground);
      pixels[i + 3] *= filled ? drawn : 1 - drawn;
      pixels[i] = pixels[i + 1] = pixels[i + 2] = 255;
      seen += pixels[i + 3] / 255;
      if (pixels[i + 3] < 40) continue;
      const [x, y] = [(i / 4) % SIZE, Math.floor(i / 4 / SIZE)];
      [left, top, right, bottom] = [Math.min(left, x), Math.min(top, y), Math.max(right, x + 1), Math.max(bottom, y + 1)];
    }
    if (seen < SIZE * SIZE * 0.02) return null;
    const side = Math.max(right - left, bottom - top);
    return { x: (left + right - side) / 2, y: (top + bottom - side) / 2, side };
  }
</script>

<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import type { Snippet } from "svelte";

  // A site's own icon as a white mark, for where avalon's signs are of one
  // colour. Fills whoever places it; `fallback` stands there without one.
  let { icon, fallback }: { icon: string; fallback: Snippet } = $props();

  let canvas = $state<HTMLCanvasElement>();
  let ready = $state(false);

  $effect(() => {
    ready = false;
    if (!canvas || !icon.startsWith("https://")) return;
    const context = canvas.getContext("2d", { willReadFrequently: true })!;
    const image = new Image();
    image.crossOrigin = "anonymous";
    image.onload = () => {
      const scale = SIZE / Math.max(image.naturalWidth || SIZE, image.naturalHeight || SIZE);
      const [width, height] = [(image.naturalWidth || SIZE) * scale, (image.naturalHeight || SIZE) * scale];
      context.clearRect(0, 0, SIZE, SIZE);
      context.drawImage(image, (SIZE - width) / 2, (SIZE - height) / 2, width, height);
      const picture = context.getImageData(0, 0, SIZE, SIZE);
      const mark = whiten(picture);
      if (!mark) return;
      const drawn = new OffscreenCanvas(SIZE, SIZE);
      drawn.getContext("2d")!.putImageData(picture, 0, 0);
      context.clearRect(0, 0, SIZE, SIZE);
      // As large as there is room for, whatever ground it stood on.
      context.drawImage(drawn, mark.x, mark.y, mark.side, mark.side, 0, 0, SIZE, SIZE);
      ready = true;
    };
    // Its own address: what the web view kept of the same picture may not be read.
    image.src = `${convertFileSrc(icon, "remote")}?plain`;
    return () => (image.onload = null);
  });
</script>

<canvas bind:this={canvas} width={SIZE} height={SIZE} hidden={!ready}></canvas>
{#if !ready}{@render fallback()}{/if}

<style>
  canvas {
    display: block;
    width: 100%;
    height: 100%;
  }

  canvas[hidden] {
    display: none;
  }
</style>
