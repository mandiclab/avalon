<script lang="ts">
  import { Scene } from "../../scenes";
  import type { Game } from "../types";

  let { games, owned }: { games: Game[]; owned: Game[] } = $props();
</script>

<!--
  Avalon's own theme: what is on screen when no game art is. A deep navy field
  with a few large soft lights drifting very slowly, in the spirit of the PS2
  menu (behind the space scene they are its nebulae). It sits behind every
  view, so it stays continuous when switching views. On top of it lives the
  scene that shows the games' progress (ui/src/scenes).

  Every light is a pre-drawn radial gradient moved only with transform and
  opacity, so the drift is composited on the GPU and never repaints.
-->
<div class="ambient" aria-hidden="true">
  <div class="light one"></div>
  <div class="light two"></div>
  <div class="light three"></div>
  {#if Scene}
    <Scene {games} {owned} />
  {/if}
</div>

<style>
  .ambient {
    position: fixed;
    inset: 0;
    overflow: hidden;
    background: radial-gradient(120% 90% at 30% 20%, #081330 0%, #030817 55%, #010208 100%);
  }

  .light {
    position: absolute;
    width: 90vmax;
    height: 90vmax;
    left: calc(50% - 45vmax);
    top: calc(50% - 45vmax);
    will-change: transform;
    animation: var(--motion-ambient) var(--ease-in-out) infinite alternate;
  }

  /* Soft blue, the main glow. */
  .one {
    background: radial-gradient(closest-side, rgb(58 110 232 / 0.5), rgb(58 110 232 / 0) 100%);
    animation-name: drift-one;
  }

  /* Cool cyan, smaller and fainter. */
  .two {
    background: radial-gradient(closest-side, rgb(40 170 220 / 0.28), rgb(40 170 220 / 0) 100%);
    animation-name: drift-two;
    animation-duration: calc(var(--motion-ambient) * 1.3);
  }

  /* A touch of violet low on the screen. */
  .three {
    background: radial-gradient(closest-side, rgb(110 72 210 / 0.32), rgb(110 72 210 / 0) 100%);
    animation-name: drift-three;
    animation-duration: calc(var(--motion-ambient) * 1.6);
  }

  @keyframes drift-one {
    from {
      transform: translate(-28vw, -22vh) scale(1);
    }
    to {
      transform: translate(14vw, -6vh) scale(1.15);
    }
  }

  @keyframes drift-two {
    from {
      transform: translate(30vw, -18vh) scale(0.7);
    }
    to {
      transform: translate(6vw, 10vh) scale(0.85);
    }
  }

  @keyframes drift-three {
    from {
      transform: translate(-10vw, 34vh) scale(0.8);
    }
    to {
      transform: translate(24vw, 26vh) scale(0.95);
    }
  }

</style>
