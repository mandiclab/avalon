<script lang="ts">
  import { untrack } from "svelte";
  import { drawBody } from "../../scenes";
  import type { Game } from "../types";

  // A game as the body it is in avalon's space.
  // `side`: how large it is drawn (px), where it is small or there are many.
  let { game, side }: { game: Game; side?: number } = $props();

  let canvas: HTMLCanvasElement;
  // Only for another game: the same one read again looks the same.
  const id = $derived(game.id);
  $effect(() => {
    void id;
    return untrack(() => drawBody(canvas, game, side));
  });
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>
  canvas {
    display: block;
    width: 100%;
    height: 100%;
  }
</style>
