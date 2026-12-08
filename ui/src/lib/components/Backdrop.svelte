<script lang="ts">
  import { imageSources } from "../api";
  import { backdropSwap } from "../motion";
  import type { Game } from "../types";
  import FallbackImage from "./FallbackImage.svelte";

  let { game }: { game: Game | null } = $props();

  // Wide hero art, or the cover when a game has none.
  const sources = $derived(
    game ? [...imageSources(game.artwork.hero), ...imageSources(game.artwork.cover)] : [],
  );
</script>

<div class="backdrop">
  {#key game?.id}
    <div
      class="layer"
      in:backdropSwap={{ leaving: false }}
      out:backdropSwap={{ leaving: true }}
    >
      <div class="pan">
        <FallbackImage {sources} />
      </div>
    </div>
  {/key}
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

  /* While a game stays selected its art drifts slowly from left to right and back.
     The curve starts moving at once and only eases into each end. */
  .pan {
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
