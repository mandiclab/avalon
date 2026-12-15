<script lang="ts">
  import type { Case } from "../shelfThemes.svelte";
  import { stage } from "../stage.svelte";
  import type { Game } from "../types";
  import GameCase from "./GameCase.svelte";

  // A game in its box as a tile of a shelf, on Home and in the Library: what
  // Cover is for a plain one. Chosen, it turns to you and comes a little nearer.
  interface Props {
    /** None: an empty box with a +, for adding a game to the shelf. */
    game: Game | null;
    box: Case;
    focused?: boolean;
    /** Picked up to be moved. */
    held?: boolean;
    pulsing?: boolean;
    /** The sign in its corner, and which (Badge). */
    marked?: boolean;
    mark?: "home" | "tick";
    label?: string;
  }

  let { game, box, focused = false, held = false, pulsing = false, marked = false, mark = "home", label }: Props = $props();
</script>

<!-- On its game's page the box is there, so not drawn here. -->
<div class="tile" class:focused class:held class:away={focused && game && stage.page === game.id} data-game={game?.id} aria-label={label}>
  <GameCase {game} {box} chosen={focused} outlined={focused} {pulsing} {marked} {mark} />
</div>

<style>
  .tile {
    transform-origin: center bottom;
    transition: transform var(--motion-glide) var(--ease-glide);
  }

  .focused {
    position: relative;
    z-index: 1;
    transform: scale(1.09);
  }

  .held {
    transform: translateY(-2.5%) scale(1.09);
  }

  .away {
    visibility: hidden;
  }
</style>
