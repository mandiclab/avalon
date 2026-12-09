<script lang="ts">
  import { untrack, type Snippet } from "svelte";

  interface Props {
    focused?: boolean;
    /** Permanent outline, no lift (in Add games: in the library). Changing it
        plays a short ring: outwards when marked, inwards when unmarked. */
    marked?: boolean;
    /** Darker than the rest (e.g. not installed, or not usable right now). */
    dimmed?: boolean;
    /** Picked up to be moved: lifted above the row. */
    held?: boolean;
    pulsing?: boolean;
    label?: string;
    children: Snippet;
  }

  let {
    focused = false,
    marked = false,
    dimmed = false,
    held = false,
    pulsing = false,
    label,
    children,
  }: Props = $props();

  // The ring only answers a change made while the tile is on screen, never the
  // state it was first drawn with.
  let wasMarked = untrack(() => marked);
  let rings = 0;
  let ring = $state<{ id: number; marked: boolean } | null>(null);
  $effect(() => {
    if (marked === wasMarked) return;
    wasMarked = marked;
    ring = { id: ++rings, marked };
  });
</script>

<!--
  A focusable 2:3 tile (box art, the library, add and edit tiles). Its height
  comes from the parent's --cover-height. Focus lifts it (no overshoot) and
  sweeps a highlight across it. Timing comes from the motion tokens (lib/motion.ts).
-->
<div class="tile" class:focused class:marked class:dimmed class:held class:pulsing aria-label={label} data-nav>
  <div class="art">
    {@render children()}
  </div>
  {#if ring}
    {#key ring.id}
      <span class="ring" class:out={ring.marked} class:in={!ring.marked} onanimationend={() => (ring = null)}></span>
    {/key}
  {/if}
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

  .marked,
  .focused {
    outline-color: var(--accent);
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

  /* Add/remove feedback: a white ring that leaves the tile with a flash of light
     when it is added, and closes in on it when it is removed. */
  .ring {
    position: absolute;
    inset: 0;
    z-index: 3;
    outline: 0.35vh solid var(--accent);
    pointer-events: none;
    animation: var(--motion-scene) var(--ease-scene) forwards;
  }

  /* The flash fades with the ring's opacity: nothing but transform and opacity animates. */
  .ring.out {
    background: rgb(255 255 255 / 0.3);
    animation-name: ring-out;
  }

  .ring.in {
    animation-name: ring-in;
  }

  @keyframes ring-out {
    from {
      transform: scale(1);
      opacity: 1;
    }
    to {
      transform: scale(1.18);
      opacity: 0;
    }
  }

  @keyframes ring-in {
    from {
      transform: scale(1.18);
      opacity: 0;
    }
    35% {
      opacity: 0.9;
    }
    to {
      transform: scale(1);
      opacity: 0;
    }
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
