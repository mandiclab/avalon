<script lang="ts">
  import { imageSources } from "../api";
  import type { Game } from "../types";
  import FallbackImage from "./FallbackImage.svelte";
  import Tile from "./Tile.svelte";

  interface Props {
    game: Game;
    focused?: boolean;
    /** Permanent outline (in Add games: in the library). */
    marked?: boolean;
    /** Picked up to be moved (home edit mode). */
    held?: boolean;
    pulsing?: boolean;
  }

  let { game, focused = false, marked = false, held = false, pulsing = false }: Props = $props();
</script>

<!-- Games that are not installed sit darker. -->
<Tile {focused} {marked} {held} {pulsing} dimmed={!game.installed}>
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
