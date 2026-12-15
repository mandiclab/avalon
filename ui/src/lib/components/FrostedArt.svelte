<script lang="ts">
  import { backdropSources, firstDecoded } from "../images";
  import type { Game } from "../types";

  // Frosted glass over a game's art. The glass is not worked out live: it is a
  // small copy of the art, blurred once, that only fades in and out over the
  // sharp one, so it costs a TV nothing.
  let { game, shown }: { game: Game; shown: boolean } = $props();

  /** The copy's size; the screen stretches it, which softens it further. */
  const WIDTH = 320;
  const HEIGHT = 180;
  /** Shrinking to this first is the blur: what is smaller than a pixel here is gone. */
  const SOFT = 40;

  let canvas: HTMLCanvasElement;

  $effect(() => {
    let current = true;
    firstDecoded(backdropSources(game)).then(async (src) => {
      if (!src || !current) return;
      const image = new Image();
      image.src = src;
      await image.decode();
      if (current) frost(image);
    });
    return () => (current = false);
  });

  function frost(image: HTMLImageElement) {
    const soft = document.createElement("canvas");
    soft.width = SOFT;
    soft.height = (SOFT * HEIGHT) / WIDTH;
    const small = soft.getContext("2d");
    const large = canvas.getContext("2d");
    if (!small || !large) return;
    small.imageSmoothingQuality = large.imageSmoothingQuality = "high";
    // The middle of the art, as the backdrop shows it (cover).
    const scale = Math.min(image.naturalWidth / WIDTH, image.naturalHeight / HEIGHT);
    const [width, height] = [WIDTH * scale, HEIGHT * scale];
    const [x, y] = [(image.naturalWidth - width) / 2, (image.naturalHeight - height) / 2];
    small.drawImage(image, x, y, width, height, 0, 0, soft.width, soft.height);
    large.drawImage(soft, 0, 0, WIDTH, HEIGHT);
  }
</script>

<div class="frost" class:shown>
  <canvas bind:this={canvas} width={WIDTH} height={HEIGHT}></canvas>
  <div class="tint"></div>
</div>

<style>
  .frost,
  .tint,
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }

  .frost {
    opacity: 0;
    will-change: opacity;
    transition: opacity calc(var(--motion-level) * 0.8) var(--ease-page);
  }

  .frost.shown {
    opacity: 1;
    transition-duration: var(--motion-level);
  }

  .tint {
    background: rgb(8 10 12 / 0.74);
  }
</style>
