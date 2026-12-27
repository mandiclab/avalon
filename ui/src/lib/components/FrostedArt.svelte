<script lang="ts">
  import { FROST, frost } from "../frost";
  import { backdropSources, firstImage } from "../images";
  import type { Game } from "../types";

  // Frosted glass over a game's art. The glass is not worked out live: it is a
  // small copy of the art, blurred once, that only fades in and out over the
  // sharp one, so it costs a TV nothing.
  let { game, shown }: { game: Game; shown: boolean } = $props();

  let canvas: HTMLCanvasElement;

  $effect(() => {
    let current = true;
    firstImage(backdropSources(game)).then((image) => {
      if (image && current) frost(image, canvas);
    });
    return () => (current = false);
  });
</script>

<div class="frost" class:shown>
  <canvas bind:this={canvas} width={FROST.width} height={FROST.height}></canvas>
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
