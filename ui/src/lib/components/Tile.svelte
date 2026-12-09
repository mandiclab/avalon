<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    focused?: boolean;
    /** Picked (in Add games: in the library): lifted and bright, without the outline. */
    raised?: boolean;
    pulsing?: boolean;
    label?: string;
    children: Snippet;
  }

  let { focused = false, raised = false, pulsing = false, label, children }: Props = $props();
</script>

<!--
  A focusable 2:3 tile (box art, the "add" tile). Its height comes from the
  parent's --cover-height. Focus lifts it (no overshoot) and sweeps
  a highlight across it; unfocused tiles sit back, slightly dimmed. Timing comes
  from the motion tokens (lib/motion.ts).
-->
<div class="tile" class:focused class:raised class:pulsing aria-label={label} data-nav>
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

  /* Raised tiles are lifted like a focused one; only focus adds the white
     outline and the highlight sweep. */
  .raised,
  .focused {
    transform: scale(1.09);
    z-index: 1;
  }

  .focused {
    outline-color: var(--accent);
  }

  /* Dims unfocused tiles: an overlay fading in and out, cheaper than a filter. */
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

  .raised::before,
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
