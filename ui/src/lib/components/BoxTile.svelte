<script lang="ts">
  import type { Case } from "../shelfThemes.svelte";
  import { stage } from "../stage.svelte";
  import type { Game } from "../types";
  import GameCase from "./GameCase.svelte";

  // A game in its box as a tile of a shelf, on Home and in the Library: what
  // Cover is for a plain one. Chosen, it turns to you, and that is all: it does
  // not grow, and only has a white line round it where the cursor would be hard
  // to find without one (`framed`).
  interface Props {
    /** None: an empty box with a +, for adding a game to the shelf. */
    game: Game | null;
    box: Case;
    focused?: boolean;
    /** The white line of the cursor, while it is on it. */
    framed?: boolean;
    /** It stands spine out among the others, until it is chosen; `faced`: its front is ready for that. */
    shelved?: boolean;
    faced?: boolean;
    /** Picked up to be moved. */
    held?: boolean;
    pulsing?: boolean;
    /** The sign in its corner, and which (Badge). */
    marked?: boolean;
    mark?: "home" | "tick";
    label?: string;
  }

  let { game, box, focused = false, framed = false, shelved = false, faced = true, held = false, pulsing = false, marked = false, mark = "home", label }: Props = $props();
</script>

<!-- On its game's page the box is there, so not drawn here. -->
<div class="tile" class:focused class:held class:away={focused && game && stage.page === game.id} data-game={game?.id} aria-label={label}>
  <GameCase {game} {box} chosen={focused} {shelved} {faced} outlined={framed && focused} {pulsing} {marked} {mark} />
</div>

<style>
  .tile {
    transform-origin: center bottom;
    transition: transform var(--motion-glide) var(--ease-glide);
  }

  .focused {
    position: relative;
    z-index: 1;
  }

  .held {
    transform: translateY(-4%);
  }

  .away {
    visibility: hidden;
  }
</style>
