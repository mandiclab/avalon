<script lang="ts">
  import { untrack, type Snippet } from "svelte";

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
    label,
    gameId,
    away = false,
    children,
  }: Props = $props();

  // The press only answers a change made while the tile is on screen, never
  // the state it was first drawn with. Two identical animations take turns so
  // a quick second press restarts it.
  let wasMarked = untrack(() => marked);
  // Each tile's own cut-out (an SVG mask needs an id unique on the page).
  const cutout = $props.id();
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
  class:marked
  class:dimmed
  class:held
  class:pulsing
  class:away
  aria-label={label}
  data-game={gameId}
  data-nav
>
  <div class="art" class:press-a={presses % 2 === 1} class:press-b={presses > 0 && presses % 2 === 0}>
    {@render children()}
    <!-- Marked (on the home row): a white square in the corner with the Home
         tile's house cut out of it, so the art shows through its line. -->
    <svg class="badge" viewBox="0 0 24 24" aria-hidden="true">
      <mask id={cutout}>
        <rect width="24" height="24" fill="#fff" />
        <!-- The Home tile's own house, its line cut out of the square. -->
        <g class="house">
          <path d={mark === "home" ? "M2 11.5L12 3l10 8.5M5.5 8.5v12h13v-12" : "M2.5 12l6.5 6.5L21.5 5"} transform="translate(12 12.2) scale(0.6) translate(-12 -11.75)" />
        </g>
      </mask>
      <rect width="24" height="24" fill="var(--accent)" mask="url(#{cutout})" />
    </svg>
  </div>
</div>

<style>
  .tile {
    position: relative;
    flex: none;
    height: var(--cover-height);
    aspect-ratio: 2 / 3;
    background: rgb(255 255 255 / 0.06);
    outline: 0.35vh solid transparent;
    transform-origin: center bottom;
    /* Only transform and opacity animate: both run on the GPU compositor and
       hold 60 fps without repainting the art. */
    will-change: transform;
    transition:
      transform var(--motion-element) var(--ease-out),
      outline-color var(--motion-micro) var(--ease-out);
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

  .focused {
    outline-color: var(--accent);
  }

  /* Marked tiles carry a white square with the Home tile's house cut out of it. Marking:
     the square appears, then the house rises out of its floor into place;
     unmarking, it sinks back before the square goes. Transforms only. */
  .badge {
    position: absolute;
    top: 0;
    right: 0;
    z-index: 3;
    width: 26%;
    height: auto;
    aspect-ratio: 1;
    opacity: 0;
    transform: scale(0.6);
    transform-origin: top right;
    transition:
      opacity var(--motion-element) var(--ease-out) 220ms,
      transform var(--motion-element) var(--ease-out) 220ms;
  }

  .marked .badge {
    opacity: 1;
    transform: none;
    transition-delay: 0ms;
  }

  .house {
    fill: none;
    stroke: #000;
    stroke-width: 1.6;
    stroke-linejoin: miter;
    transform: translateY(3px) scale(0);
    transform-origin: 12px 18px;
    transform-box: view-box;
    transition: transform 220ms var(--ease-in-out);
  }

  .marked .house {
    transform: none;
    transition: transform var(--motion-glide) var(--ease-out) 160ms;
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
