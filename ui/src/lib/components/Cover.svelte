<script lang="ts">
  import { imageSources } from "../api";
  import type { Game } from "../types";
  import FallbackImage from "./FallbackImage.svelte";
  import Tile from "./Tile.svelte";

  interface Props {
    game: Game;
    focused?: boolean;
    checked?: boolean;
    pulsing?: boolean;
  }

  let { game, focused = false, checked = false, pulsing = false }: Props = $props();
</script>

<Tile {focused} {pulsing}>
  <FallbackImage sources={imageSources(game.artwork.cover)} alt={game.title}>
    {#snippet fallback()}
      <span class="title">{game.title}</span>
    {/snippet}
  </FallbackImage>
  {#if checked}
    <span class="check" aria-label="In library">✓</span>
  {/if}
</Tile>

<style>
  .title {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    padding: 1.5vh;
    text-align: center;
    font-size: calc(var(--cover-height) * 0.07);
    font-weight: 600;
  }

  .check {
    position: absolute;
    z-index: 3;
    top: 1vh;
    right: 1vh;
    display: grid;
    place-items: center;
    width: 3.2vh;
    height: 3.2vh;
    background: var(--accent);
    color: #000;
    font-size: 2vh;
    font-weight: 800;
  }
</style>
