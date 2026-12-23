<script lang="ts">
  import { BODY } from "../../scenes";
  import { TROPHY } from "../shapes";
  import type { Game } from "../types";
  import Sphere from "./Sphere.svelte";

  // A perfect game's trophy: avalon's cup, and in it the game as the body it is
  // in space, so no two are alike. As wide as whoever places it says.
  let { game }: { game: Game } = $props();

  /** The cup's grid, with room above it for the body. */
  const WIDE = 24;
  const ABOVE = 5.4;
  const FOOT = 21;
  /** Where the body lies in the cup, and how large. */
  const MIDDLE = 1.1;
  const RADIUS = 5;
  /** The body's picture, its glow included. */
  const side = RADIUS / BODY;
  /** Sharp enough at four times this size on a 4K screen, and quick to draw. */
  const PIXELS = 176;
</script>

<div class="trophy" style:aspect-ratio="{WIDE} / {FOOT + ABOVE}">
  <div
    class="body"
    style:width="{(side / WIDE) * 100}%"
    style:left="{((WIDE - side) / 2 / WIDE) * 100}%"
    style:top="{((MIDDLE + ABOVE - side / 2) / (FOOT + ABOVE)) * 100}%"
  >
    <Sphere {game} side={PIXELS} />
  </div>
  <!-- Light on its left half, and its right in the shade. -->
  <svg viewBox="0 {-ABOVE} {WIDE} {FOOT + ABOVE}" aria-hidden="true">
    <path class="shade" d={TROPHY} />
    <path class="light" d={TROPHY} />
  </svg>
</div>

<style>
  .trophy {
    position: relative;
    width: 100%;
  }

  .body {
    position: absolute;
  }

  svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }

  .shade {
    fill: #b9c1d0;
  }

  .light {
    fill: #fff;
    clip-path: polygon(0 0, 50% 0, 50% 100%, 0 100%);
  }
</style>
