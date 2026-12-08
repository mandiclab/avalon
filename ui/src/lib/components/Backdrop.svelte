<script lang="ts">
  import { imageSources } from "../api";
  import { firstDecoded } from "../images";
  import { backdropSwap } from "../motion";
  import type { Game } from "../types";

  let { game }: { game: Game | null } = $props();

  // What is on screen. It only changes once the next image is decoded, so the
  // swap animation never waits on the decoder.
  let shown = $state<{ id: string; src: string } | null>(null);

  $effect(() => {
    const target = game;
    if (!target) {
      shown = null;
      return;
    }
    let current = true;
    // Wide hero art, or the cover when a game has none.
    const sources = [...imageSources(target.artwork.hero), ...imageSources(target.artwork.cover)];
    firstDecoded(sources).then((src) => {
      if (current) shown = src ? { id: target.id, src } : null;
    });
    return () => {
      current = false;
    };
  });
</script>

<div class="backdrop">
  <!-- The key block must directly wrap the layer: Svelte only plays a
       transition when its own block is the one being created or destroyed. -->
  {#if shown}
    {#key shown.id}
      <div class="layer" in:backdropSwap={{ leaving: false }} out:backdropSwap={{ leaving: true }}>
        <img class="pan" src={shown.src} alt="" />
      </div>
    {/key}
  {/if}
  <div class="shade"></div>
</div>

<style>
  .backdrop,
  .layer,
  .pan,
  .shade {
    position: absolute;
    inset: 0;
  }

  .backdrop {
    overflow: hidden;
  }

  .layer {
    will-change: transform, opacity;
  }

  /* While a game stays selected its art drifts slowly from left to right and back. */
  .pan {
    width: 100%;
    height: 100%;
    object-fit: cover;
    animation: pan var(--motion-pan) var(--ease-drift) infinite alternate;
    will-change: transform;
  }

  @keyframes pan {
    from {
      transform: scale(1.08) translateX(-3%);
    }
    to {
      transform: scale(1.08) translateX(3%);
    }
  }

  /* Darkens the bottom so the shelf and title stay readable on any art. */
  .shade {
    background: linear-gradient(to top, rgb(0 0 0 / 0.9) 0%, rgb(0 0 0 / 0.45) 38%, rgb(0 0 0 / 0) 65%);
  }
</style>
