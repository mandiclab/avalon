<script lang="ts" module>
  /** What is said along the foot of a cover: a game's price, or why it has none. */
  export interface CoverTag {
    text: string;
    /** It costs this many percent less today. */
    off?: number;
    /** Said quietly: there is nothing to have. */
    dim?: boolean;
  }
</script>

<script lang="ts">
  import { fade } from "svelte/transition";
  import { imageSources } from "../api";
  import type { Cursor } from "../cursors.svelte";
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
    /** The cursors of the other players that are on it. */
    guests?: Cursor[];
    /** On the home row (in the Library): a house in the corner. */
    marked?: boolean;
    /** Or a tick: on the shelf games are being put on. */
    mark?: "home" | "tick";
    /** Picked up to be moved (home edit mode). */
    held?: boolean;
    pulsing?: boolean;
    /** On the wishlist. */
    tag?: CoverTag | null;
  }

  let { game, focused = false, guests, marked = false, mark = "home", held = false, pulsing = false, tag = null }: Props = $props();

  const progress = $derived(downloads[played(game).id]);
</script>

<!-- Every game in its full colours, installed or not (its own page says which). -->
<Tile {focused} {guests} {marked} {mark} {held} {pulsing} gameId={game.id} away={focused && stage.page === game.id}>
  <FallbackImage sources={imageSources(game.artwork.cover)} alt={game.title}>
    {#snippet fallback()}
      <span class="title">{game.title}</span>
    {/snippet}
  </FallbackImage>
  {#if tag}
    <div class="tag" class:dim={tag.dim}>
      {#if tag.off}<b>−{tag.off}%</b>{/if}<span>{tag.text}</span>
    </div>
  {/if}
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

  .tag {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    display: flex;
    align-items: stretch;
    font-size: calc(var(--cover-height) * 0.07);
    font-weight: 600;
    line-height: 1.9;
    font-variant-numeric: tabular-nums;
    background: rgb(8 9 11 / 0.88);
  }

  .tag b {
    padding: 0 0.5em;
    font-weight: 700;
    color: #08090b;
    background: var(--accent);
  }

  .tag span {
    flex: 1;
    text-align: center;
  }

  .dim span {
    color: rgb(244 244 245 / 0.6);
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
