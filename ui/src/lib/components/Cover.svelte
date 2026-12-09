<script lang="ts">
  import { imageSources } from "../api";
  import type { Game } from "../types";
  import FallbackImage from "./FallbackImage.svelte";
  import Tile from "./Tile.svelte";

  interface Props {
    game: Game;
    focused?: boolean;
    raised?: boolean;
    pulsing?: boolean;
  }

  let { game, focused = false, raised = false, pulsing = false }: Props = $props();
</script>

<Tile {focused} {raised} {pulsing}>
  <FallbackImage sources={imageSources(game.artwork.cover)} alt={game.title}>
    {#snippet fallback()}
      <span class="title">{game.title}</span>
    {/snippet}
  </FallbackImage>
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
</style>
