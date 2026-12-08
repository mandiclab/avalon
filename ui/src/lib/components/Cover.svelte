<script lang="ts">
  import { imageSources } from "../api";
  import type { Game } from "../types";
  import FallbackImage from "./FallbackImage.svelte";

  interface Props {
    game: Game;
    focused?: boolean;
    checked?: boolean;
    pulsing?: boolean;
  }

  let { game, focused = false, checked = false, pulsing = false }: Props = $props();
</script>

<!-- Box art at a 2:3 ratio; its height comes from the parent's --cover-height. -->
<div class="cover" class:focused class:pulsing data-nav>
  <FallbackImage sources={imageSources(game.artwork.cover)} alt={game.title}>
    {#snippet fallback()}
      <span class="title">{game.title}</span>
    {/snippet}
  </FallbackImage>
  {#if checked}
    <span class="check" aria-label="In library">✓</span>
  {/if}
</div>

<style>
  .cover {
    position: relative;
    flex: none;
    height: var(--cover-height);
    aspect-ratio: 2 / 3;
    border-radius: var(--radius);
    background: rgb(255 255 255 / 0.06);
    outline: 0.35vh solid transparent;
    outline-offset: 0.5vh;
    transition:
      transform 140ms ease-out,
      outline-color 140ms ease-out;
  }

  .focused {
    transform: scale(1.07);
    outline-color: var(--accent);
    z-index: 1;
  }

  .pulsing {
    animation: pulse 0.9s ease-in-out infinite alternate;
  }

  @keyframes pulse {
    to {
      opacity: 0.45;
    }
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

  .check {
    position: absolute;
    top: 1vh;
    right: 1vh;
    display: grid;
    place-items: center;
    width: 3.2vh;
    height: 3.2vh;
    border-radius: 50%;
    background: var(--accent);
    color: #000;
    font-size: 2vh;
    font-weight: 800;
  }
</style>
