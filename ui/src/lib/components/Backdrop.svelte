<script lang="ts">
  import { fade } from "svelte/transition";
  import { imageSrc } from "../api";
  import type { Game } from "../types";

  let { game }: { game: Game | null } = $props();

  // Wide hero art, or the cover when a game has none.
  const src = $derived(game ? (imageSrc(game.artwork.hero) ?? imageSrc(game.artwork.cover)) : undefined);
  let failedSrc = $state<string>();
</script>

<div class="backdrop">
  {#key src}
    {#if src && src !== failedSrc}
      <img {src} alt="" transition:fade={{ duration: 450 }} onerror={() => (failedSrc = src)} />
    {/if}
  {/key}
  <div class="shade"></div>
</div>

<style>
  .backdrop {
    position: absolute;
    inset: 0;
    overflow: hidden;
  }

  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  /* Darkens the bottom so the shelf and title stay readable on any art. */
  .shade {
    position: absolute;
    inset: 0;
    background: linear-gradient(to top, rgb(0 0 0 / 0.9) 0%, rgb(0 0 0 / 0.45) 38%, rgb(0 0 0 / 0) 65%);
  }
</style>
