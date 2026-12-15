<script lang="ts">
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import { duration, easing } from "../motion";
  import type { Case } from "../shelfThemes.svelte";
  import type { Game } from "../types";
  import GameCase from "./GameCase.svelte";

  // A game started from a shelf of boxes: its box comes to the middle of the
  // screen, opens, and the disc is taken out. The game is starting meanwhile;
  // nothing waits for this.
  interface Props {
    game: Game;
    box: Case;
    /** Where the box stands on the screen now. */
    from: DOMRect;
    /** The disc is gone. */
    onDone: () => void;
  }

  let { game, box, from, onDone }: Props = $props();

  let place: HTMLElement;
  let gameCase: ReturnType<typeof GameCase>;

  onMount(() => {
    const at = place.getBoundingClientRect();
    const x = from.left + from.width / 2 - (at.left + at.width / 2);
    const y = from.top + from.height / 2 - (at.top + at.height / 2);
    place.animate([{ transform: `translate(${x}px, ${y}px) scale(${from.height / at.height})` }, { transform: "none" }], {
      duration: 900,
      easing: easing.descent,
    });
    gameCase.open().then(onDone);
  });
</script>

<div class="opening" out:fade={{ duration: duration.screen }}>
  <div class="place" bind:this={place}>
    <GameCase bind:this={gameCase} {game} {box} chosen opens />
  </div>
</div>

<style>
  .opening {
    --cover-height: 46vh;
    --perspective: 220vh;
    position: fixed;
    inset: 0 0 12vh;
    display: grid;
    place-items: center;
    pointer-events: none;
  }
</style>
