<script lang="ts">
  import { backdropSources, firstDecoded } from "../images";
  import { drift } from "../drift";
  import { backdropSwap, duration, easing } from "../motion";
  import { stage } from "../stage.svelte";
  import type { Game } from "../types";

  // shaded: the bottom darkening for the row and title; off while the row has
  // stepped down, so it does not dim the lights and their names.
  // oncover: told whether the art covers the whole screen, so what is behind it need not be drawn.
  let {
    game,
    shaded = true,
    oncover,
  }: { game: Game | null; shaded?: boolean; oncover?: (covers: boolean) => void } = $props();

  // The art on screen, bottom to top. New art fades in on top while everything
  // beneath stays solid; once it has fully arrived, the layers it covers are
  // dropped. So however fast the user scrolls, only game art takes part in a
  // swap and the theme never shows through. Going to the theme fades all out.
  interface Layer {
    key: number;
    src: string;
  }
  let layers = $state<Layer[]>([]);
  let nextKey = 0;
  let showing: string | null = null;
  // Swaps overlapping during fast scrolling: beyond this many layers the half
  // arrived middle ones are let go, so the GPU never paints a stack of heroes.
  const MAX_LAYERS = 3;

  $effect(() => {
    const target = game;
    if (!target) {
      show(null);
      return;
    }
    let current = true;
    // Wide hero art, or the cover when a game has none. It is shown only once
    // decoded, so the swap animation never waits on the decoder.
    firstDecoded(backdropSources(target)).then((src) => {
      if (current) show(src ?? null);
    });
    return () => {
      current = false;
    };
  });

  function show(src: string | null) {
    if (!src) {
      showing = null;
      layers = [];
      oncover?.(false);
      return;
    }
    if (src === showing) return;
    showing = src;
    const kept = layers.length >= MAX_LAYERS ? [layers[0], layers[layers.length - 1]] : layers;
    layers = [...kept, { key: ++nextKey, src }];
  }

  /** While a game stays selected its art drifts slowly from left to right and back. */
  const pan = $derived({
    from: "scale(1.08) translateX(-3%)",
    to: "scale(1.08) translateX(3%)",
    duration: duration.pan,
    easing: easing.drift,
    paused: stage.away,
  });

  /** A layer has fully arrived: the ones beneath it are covered and can go. */
  function arrived(key: number) {
    const at = layers.findIndex((layer) => layer.key === key);
    if (at > 0) layers = layers.slice(at);
    if (at >= 0) oncover?.(true);
  }
</script>

<div class="backdrop">
  <!-- A layer removed while art remains is covered and goes at once; removed
       because the theme is coming, it glides out. -->
  {#each layers as layer (layer.key)}
    <div
      class="layer"
      in:backdropSwap={{ leaving: false }}
      out:backdropSwap={{ leaving: true, covered: layers.length > 0 }}
      onintroend={() => arrived(layer.key)}
    >
      <img class="pan" use:drift={pan} src={layer.src} alt="" />
    </div>
  {/each}
  <div class="shade" class:off={!shaded}></div>
  <div class="top" class:off={layers.length === 0}></div>
</div>

<style>
  .backdrop,
  .layer,
  .pan,
  .shade,
  .top {
    position: absolute;
    inset: 0;
  }

  .backdrop {
    overflow: hidden;
  }

  .layer {
    will-change: transform, opacity;
  }

  .pan {
    width: 100%;
    height: 100%;
    object-fit: cover;
    will-change: transform;
  }

  /* Darkens the bottom so the shelf and title stay readable on any art. */
  .shade {
    transition: opacity var(--motion-scene) var(--ease-scene);
    background: linear-gradient(to top, rgb(0 0 0 / 0.9) 0%, rgb(0 0 0 / 0.45) 38%, rgb(0 0 0 / 0) 65%);
  }

  .shade.off {
    opacity: 0;
  }

  /* Darkens the top too, so the player and the profile stay clear on bright art. */
  .top {
    transition: opacity var(--motion-scene) var(--ease-scene);
    background: linear-gradient(to bottom, rgb(0 0 0 / 0.72) 0%, rgb(0 0 0 / 0.45) 15%, rgb(0 0 0 / 0.15) 27%, rgb(0 0 0 / 0) 38%);
  }

  .top.off {
    opacity: 0;
  }
</style>
