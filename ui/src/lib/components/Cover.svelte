<script lang="ts">
  import { fade } from "svelte/transition";
  import { imageSources } from "../api";
  import { downloads } from "../downloads.svelte";
  import { duration } from "../motion";
  import { stage } from "../stage.svelte";
  import type { Game } from "../types";
  import { played } from "../versions";
  import FallbackImage from "./FallbackImage.svelte";
  import Tile from "./Tile.svelte";

  interface Props {
    game: Game;
    focused?: boolean;
    /** On the home row (in the Library): a house in the corner. */
    marked?: boolean;
    /** Or a tick: on the shelf games are being put on. */
    mark?: "home" | "tick";
    /** Picked up to be moved (home edit mode). */
    held?: boolean;
    pulsing?: boolean;
  }

  let { game, focused = false, marked = false, mark = "home", held = false, pulsing = false }: Props = $props();

  const progress = $derived(downloads[played(game).id]);
</script>

<!-- Every game in its full colours, installed or not (its own page says which). -->
<Tile {focused} {marked} {mark} {held} {pulsing} gameId={game.id} away={focused && stage.page === game.id}>
  <FallbackImage sources={imageSources(game.artwork.cover)} alt={game.title}>
    {#snippet fallback()}
      <span class="title">{game.title}</span>
    {/snippet}
  </FallbackImage>
  <!-- While Steam downloads the game: a thin white line along the bottom. -->
  {#if progress !== undefined}
    <div class="download" transition:fade={{ duration: duration.element }}>
      <div class="done" style:transform="scaleX({progress})"></div>
    </div>
  {/if}
</Tile>

<style>
  .download {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 0.35vh;
    z-index: 3;
  }

  .done {
    height: 100%;
    background: var(--accent);
    transform-origin: left;
    will-change: transform;
    transition: transform var(--motion-scene) var(--ease-scene);
  }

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
