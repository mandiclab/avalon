<script lang="ts">
  import { imageSources } from "../api";
  import type { Game } from "../types";
  import FallbackImage from "./FallbackImage.svelte";
  import Tile from "./Tile.svelte";

  interface Props {
    game: Game;
    focused?: boolean;
    /** Set back from the others (in Add games: not in the library). */
    lowered?: boolean;
    pulsing?: boolean;
  }

  let { game, focused = false, lowered = false, pulsing = false }: Props = $props();
</script>

<!-- Games that are not installed are shown in black and white. -->
<Tile {focused} {lowered} {pulsing} muted={!game.installed}>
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
