<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    focused?: boolean;
    /** Permanent outline, no lift (in Add games: in the library). */
    marked?: boolean;
    /** Darker than the rest (e.g. not installed). */
    dimmed?: boolean;
    pulsing?: boolean;
    label?: string;
    children: Snippet;
  }

  let { focused = false, marked = false, dimmed = false, pulsing = false, label, children }: Props = $props();
</script>

<!--
  A focusable 2:3 tile (box art, the "add" tile). Its height comes from the
  parent's --cover-height. Focus lifts it (no overshoot) and sweeps
  a highlight across it; unfocused tiles sit back, slightly dimmed. Timing comes
  from the motion tokens (lib/motion.ts).
-->
<div class="tile" class:focused class:marked class:dimmed class:pulsing aria-label={label} data-nav>
  {@render children()}
</div>

<style>
  .tile {
    position: relative;
    flex: none;
    height: var(--cover-height);
    aspect-ratio: 2 / 3;
    overflow: hidden;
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

  .marked,
  .focused {
    outline-color: var(--accent);
  }

  /* Dims tiles with an overlay fading in and out, cheaper than a filter. The
     resting dim of unfocused tiles comes from --tile-dim (0 turns it off). */
  .tile::before {
    content: "";
    position: absolute;
    inset: 0;
    z-index: 1;
    background: #000;
    opacity: var(--tile-dim, 0.28);
    pointer-events: none;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .dimmed::before {
    opacity: 0.55;
  }

  .focused::before {
    opacity: 0;
  }

  /* Highlight sweep, played once each time the tile gains focus. */
  .tile::after {
    content: "";
    position: absolute;
    inset: 0;
    z-index: 2;
    background: linear-gradient(110deg, transparent 30%, rgb(255 255 255 / 0.22) 50%, transparent 70%);
    transform: translateX(-120%);
    pointer-events: none;
  }

  .focused::after {
    animation: sweep var(--motion-sweep) var(--ease-in-out) 120ms;
  }

  @keyframes sweep {
    to {
      transform: translateX(120%);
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
