<script lang="ts">
  import { fade } from "svelte/transition";
  import { imageSources } from "../api";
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
    <div class="layer" transition:fade={{ duration: 450 }}>
      <FallbackImage {sources} />
    </div>
  {/key}
  <div class="shade"></div>
</div>

<style>
  .backdrop,
  .layer,
  .shade {
    position: absolute;
    inset: 0;
  }

  .backdrop {
    overflow: hidden;
  }

  /* Darkens the bottom so the shelf and title stay readable on any art. */
  .shade {
    background: linear-gradient(to top, rgb(0 0 0 / 0.9) 0%, rgb(0 0 0 / 0.45) 38%, rgb(0 0 0 / 0) 65%);
  }
</style>
