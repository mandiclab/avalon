<script lang="ts">
  import { imageSrc } from "../api";
  import type { Game } from "../types";

  interface Props {
    game: Game;
    focused?: boolean;
    checked?: boolean;
    pulsing?: boolean;
  }

  let { game, focused = false, checked = false, pulsing = false }: Props = $props();

  const src = $derived(imageSrc(game.artwork.cover));
  let failed = $state(false);
</script>

<!-- Box art at a 2:3 ratio; its height comes from the parent's --cover-height. -->
<div class="cover" class:focused class:pulsing data-nav>
  {#if src && !failed}
    <img {src} alt={game.title} loading="lazy" decoding="async" onerror={() => (failed = true)} />
  {:else}
    <span class="fallback">{game.title}</span>
  {/if}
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

  .cover img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    border-radius: inherit;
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

  .fallback {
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
