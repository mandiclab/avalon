<script lang="ts">
  import { cursors, type Cursor } from "../cursors.svelte";
  import type { Case } from "../shelfThemes.svelte";
  import { stage } from "../stage.svelte";
  import type { Game } from "../types";
  import GameCase from "./GameCase.svelte";
  import Whose from "./Whose.svelte";

  // A game in its box as a tile of a shelf, on Home and in the Library: what
  // Cover is for a plain one. Chosen, it turns to you, and comes nearer where
  // all of them show their fronts; among spines the turn says enough. It never
  // has the light a plain cover stands in; only a colour that says whose cursor
  // it is goes round its front.
  interface Props {
    /** None: an empty box with a +, for adding a game to the shelf. */
    game: Game | null;
    box: Case;
    focused?: boolean;
    /** The cursors of the other players that are on it: it turns to them too. */
    guests?: Cursor[];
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

  let { game, box, focused = false, guests = [], shelved = false, faced = true, held = false, pulsing = false, marked = false, mark = "home", label }: Props = $props();

  const chosen = $derived(focused || guests.length > 0);
  const frames = $derived([...(focused && cursors.coloured && cursors.lead ? [cursors.lead] : []), ...guests]);
</script>

<!-- On its game's page the box is there, so not drawn here. -->
<div class="tile" class:focused class:chosen class:nearer={chosen && !shelved} class:held class:away={focused && game && stage.page === game.id} data-game={game?.id} aria-label={label}>
  <GameCase {game} {box} {chosen} {frames} {shelved} {faced} {pulsing} {marked} {mark} />
  <Whose {focused} {guests} names />
</div>

<style>
  .tile {
    transform-origin: center bottom;
    transition: transform var(--motion-glide) var(--ease-glide);
  }

  .tile {
    position: relative;
  }

  .chosen {
    z-index: 1;
  }

  /* From where it stands. */
  .nearer {
    transform: scale(1.12);
  }

  .held {
    transform: translateY(-4%);
  }

  .nearer.held {
    transform: translateY(-4%) scale(1.12);
  }

  .away {
    visibility: hidden;
  }
</style>
