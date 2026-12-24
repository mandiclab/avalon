<script lang="ts">
  import { untrack, type Snippet } from "svelte";
  import Badge from "./Badge.svelte";

  interface Props {
    focused?: boolean;
    /** On the home row (in the Library): a house in the corner. Changing it
        presses the art in softly, like a button, as the house comes or goes. */
    marked?: boolean;
    /** What the corner says: the Home tile's house, or a tick (on the shelf games are being put on). */
    mark?: "home" | "tick";
    /** Darker than the rest (e.g. not installed, or not usable right now). */
    dimmed?: boolean;
    /** Picked up to be moved: lifted above the row. */
    held?: boolean;
    pulsing?: boolean;
    /** It leads somewhere, instead of being a game: filled with the theme's colour. */
    place?: boolean;
    label?: string;
    /** The game it shows, if it shows one: its page finds it by this. */
    gameId?: string;
    /** On screen elsewhere (on its game's page): not drawn here. */
    away?: boolean;
    children: Snippet;
  }

  let {
    focused = false,
    marked = false,
    mark = "home",
    dimmed = false,
    held = false,
    pulsing = false,
    place = false,
    label,
    gameId,
    away = false,
    children,
  }: Props = $props();

  // The press only answers a change made while the tile is on screen, never
  // the state it was first drawn with. Two identical animations take turns so
  // a quick second press restarts it.
  let wasMarked = untrack(() => marked);
  let presses = $state(0);
  $effect(() => {
    if (marked === wasMarked) return;
    wasMarked = marked;
    presses += 1;
  });

</script>

<!--
  A focusable 2:3 tile (box art, and the tiles left of the games). Its height
  comes from the parent's --cover-height. Focus lifts it (no overshoot) and
  sweeps a highlight across it. Timing comes from the motion tokens (lib/motion.ts).
-->
<div
  class="tile"
  class:focused
  class:dimmed
  class:held
  class:pulsing
  class:place
  class:away
  aria-label={label}
  data-game={gameId}
  data-nav
>
  <div class="art" class:press-a={presses % 2 === 1} class:press-b={presses > 0 && presses % 2 === 0}>
    {@render children()}
    <Badge on={marked} {mark} />
  </div>
</div>

<style>
  .tile {
    position: relative;
    flex: none;
    height: var(--cover-height);
    aspect-ratio: 2 / 3;
    background: rgb(255 255 255 / 0.06);
    transform-origin: center bottom;
    /* Only transform and opacity animate: both run on the GPU compositor and
       hold 60 fps without repainting the art. */
    will-change: transform;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .place {
    background: var(--tile);
  }

  /* The cursor: a white line right along the edge. It comes by its opacity: a
     colour that changes would take all of the tile's motion off the GPU. */
  .tile::after {
    content: "";
    position: absolute;
    inset: 0;
    z-index: 1;
    outline: 0.35vh solid var(--accent);
    opacity: 0;
    pointer-events: none;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .focused::after {
    opacity: 1;
  }

  /* Only focus changes a tile's size. */
  .focused {
    transform: scale(1.09);
    z-index: 1;
  }

  /* A held tile rises out of the row while it is being moved. */
  .held {
    transform: translateY(-2.5%) scale(1.09);
  }


  .art {
    position: absolute;
    inset: 0;
    overflow: hidden;
  }

  /* Dims tiles with an overlay fading in and out, cheaper than a filter. */
  .art::before {
    content: "";
    position: absolute;
    inset: 0;
    z-index: 1;
    background: #000;
    opacity: 0;
    pointer-events: none;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .dimmed .art::before {
    opacity: 0.55;
  }

  .focused .art::before {
    opacity: 0;
  }

  /* Highlight sweep, played once each time the tile gains focus. */
  .art::after {
    content: "";
    position: absolute;
    inset: 0;
    z-index: 2;
    background: linear-gradient(110deg, transparent 30%, rgb(255 255 255 / 0.22) 50%, transparent 70%);
    transform: translateX(-120%);
    pointer-events: none;
  }

  .focused .art::after {
    animation: sweep var(--motion-sweep) var(--ease-in-out) 120ms;
  }

  @keyframes sweep {
    to {
      transform: translateX(120%);
    }
  }

  /* Marking or unmarking: the art sinks in a little and settles back, like a
     soft button press. Inside the tile, so it never reaches past its edges. */
  .press-a {
    animation: press-a var(--motion-press) var(--ease-glide);
  }

  .press-b {
    animation: press-b var(--motion-press) var(--ease-glide);
  }

  @keyframes press-a {
    30% {
      transform: scale(0.95);
    }
  }

  @keyframes press-b {
    30% {
      transform: scale(0.95);
    }
  }

  .away {
    visibility: hidden;
  }

  .pulsing {
    animation: pulse 0.9s ease-in-out infinite alternate;
  }

  @keyframes pulse {
    to {
      opacity: 0.45;
    }
  }
</style>
