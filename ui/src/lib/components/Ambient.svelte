<script lang="ts">
  import { cubicInOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { coverHue, distinctColors, type CoverHue } from "../colors";
  import { duration } from "../motion";
  import { stage } from "../stage.svelte";
  import type { Game } from "../types";
  import { innerHeight, innerWidth } from "svelte/reactivity/window";

  // One small light per game on the home row, in the game's own colour. Its
  // diameter grows with the hours played, and it twinkles softly.
  let { games }: { games: Game[] } = $props();

  let hues = $state<Record<string, CoverHue>>({});
  $effect(() => {
    for (const game of games) {
      if (game.id in hues) continue;
      coverHue(game).then((hue) => {
        if (hue !== null) hues[game.id] = hue;
      });
    }
  });

  // In row order, so the spreading is stable while the row stays the same.
  const colors = $derived(
    distinctColors(games.filter((game) => game.id in hues).map((game) => [game.id, hues[game.id]])),
  );

  // Core diameter in vh by hours played: grows faster and faster, so a game
  // with a thousand hours stands out. 0 h a fine point, 10 h noticeable,
  // 100 h solid, 1000 h big.
  const MIN_CORE = 0.25;
  const DOUBLINGS_PER_DECADE = 1.2;
  const coreSize = (minutes: number) =>
    MIN_CORE * 2 ** (Math.log10(1 + minutes / 60) * DOUBLINGS_PER_DECADE);

  // Free room for the lights, as fractions of the screen: margins at the edges,
  // a gap above the home row (more than a light drifts), and a soft ramp where
  // the row ends, so lights past its end may come all the way down.
  const EDGE_X = 0.03;
  const EDGE_TOP = 0.06;
  const EDGE_BOTTOM = 0.08;
  const SHELF_GAP = 0.06;
  const PAST_SHELF = 0.02;
  const RAMP = 0.12;

  /**
   * Where a light with stable coordinates (u, v) in [0, 1] sits, in px. Each
   * light keeps its place relative to the free room: x across the whole width,
   * y down the free height of its own column, so when the room changes every
   * light glides to its new spot and none ever lands on the row.
   */
  function place(u: number, v: number, width: number, height: number) {
    const x = width * (EDGE_X + u * (1 - 2 * EDGE_X));
    const top = height * EDGE_TOP;
    const floor = height * (1 - EDGE_BOTTOM);
    const shelf = stage.shelf;
    let bottom = floor;
    if (shelf) {
      const past = (x - shelf.right - width * PAST_SHELF) / (width * RAMP);
      const t = smoothstep(Math.min(Math.max(past, 0), 1));
      const aboveShelf = Math.max(shelf.top - height * SHELF_GAP, top);
      bottom = aboveShelf + (floor - aboveShelf) * t;
    }
    return { x, y: top + v * (bottom - top) };
  }

  const smoothstep = (t: number) => t * t * (3 - 2 * t);

  // Spots come from the R2 low-discrepancy sequence, taken in row order: any
  // number of lights covers the room evenly, without clumps or empty corners,
  // and adding a game (it goes to the end of the row) leaves the others where
  // they are. A little stable jitter keeps the pattern from looking regular.
  const R2_X = 0.7548776662466927;
  const R2_Y = 0.5698402909980532;
  const JITTER = 0.05;
  const frac = (n: number) => n - Math.floor(n);
  const clamp01 = (n: number) => Math.min(Math.max(n, 0), 1);

  function spot(index: number, seed: number) {
    return {
      u: clamp01(frac(0.5 + index * R2_X) + (random(seed, 1) - 0.5) * JITTER),
      v: clamp01(frac(0.5 + index * R2_Y) + (random(seed, 2) - 0.5) * JITTER),
    };
  }

  // Each game's light keeps its own spot in the free room and moves its own way.
  const sparks = $derived(
    games.flatMap((game, index) => {
      if (!colors.has(game.id)) return [];
      const seed = hash(game.id);
      const { u, v } = spot(index, seed);
      return [
        {
          id: game.id,
          color: colors.get(game.id)!,
          ...place(u, v, innerWidth.current ?? 0, innerHeight.current ?? 0),
          title: game.title,
          hours: playtimeText(game.playtime ?? 0),
          // Lights near the right edge carry their name on the left.
          labelLeft: u > LABEL_FLIP,
          dx: (random(seed, 3) - 0.5) * 8,
          dy: (random(seed, 4) - 0.5) * 8,
          // Each light takes its own time, so they never move in step.
          duration: 0.5 + random(seed, 5) * 0.5,
          delay: -random(seed, 6),
          size: coreSize(game.playtime ?? 0),
          twinkle: 0.7 + random(seed, 7) * 0.9,
          twinkleDelay: -random(seed, 8) * 2,
        },
      ];
    }),
  );

  const LABEL_FLIP = 0.75;

  function playtimeText(minutes: number): string {
    if (minutes === 0) return "Not played yet";
    if (minutes < 60) return `${minutes} min`;
    return `${Math.round(minutes / 60).toLocaleString("en-US")} h`;
  }

  /** FNV-1a: a stable number for a game id. */
  function hash(text: string): number {
    let h = 0x811c9dc5;
    for (let i = 0; i < text.length; i++) h = Math.imul(h ^ text.charCodeAt(i), 0x01000193);
    return h >>> 0;
  }

  /** A stable value in [0, 1) for one property (`salt`) of a game. */
  function random(seed: number, salt: number): number {
    return (hash(`${seed}:${salt}`) % 10_000) / 10_000;
  }
</script>

<!--
  Avalon's own theme: what is on screen when no game art is. A deep navy field
  with a few large soft lights drifting very slowly, in the spirit of the PS2
  menu, and a small light for every game on the home row. It sits behind every view,
  so it stays continuous when switching views.

  Everything is a pre-drawn radial gradient moved only with transform and
  opacity, so the drift is composited on the GPU and never repaints.
-->
<div class="ambient" aria-hidden="true">
  <div class="light one"></div>
  <div class="light two"></div>
  <div class="light three"></div>
  {#each sparks as spark (spark.id)}
    <div
      class="place"
      style:transform="translate({spark.x}px, {spark.y}px)"
      transition:fade={{ duration: duration.sweep, easing: cubicInOut }}
    >
    <div
      class="spark"
      style:--color={spark.color}
      style:--dx="{spark.dx}vw"
      style:--dy="{spark.dy}vh"
      style:--size="{spark.size}vh"
      style:animation-duration="calc(var(--motion-ambient) * {spark.duration})"
      style:animation-delay="calc(var(--motion-ambient) * {spark.delay})"
    >
      <div
        class="glint"
        style:animation-duration="calc(var(--motion-twinkle) * {spark.twinkle})"
        style:animation-delay="calc(var(--motion-twinkle) * {spark.twinkleDelay})"
      ></div>
      <!-- While exploring: which game the light is and how long it was played.
           Shown once the row has stepped down and the lights have settled. -->
      {#if stage.exploring}
        <div class="label" class:left={spark.labelLeft}
          in:fade={{ delay: duration.scene, duration: duration.scene }}
          out:fade={{ duration: duration.element }}>
          <span class="name">{spark.title}</span>
          <span class="hours">{spark.hours}</span>
        </div>
      {/if}
    </div>
    </div>
  {/each}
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

  /* A game's light: a crisp core in its colour with a small, faint halo
     (three times the core), drawn once and only moved. */
  /* Where the light rests; it glides there when the free room changes. */
  .place {
    position: absolute;
    left: 0;
    top: 0;
    will-change: transform;
    transition: transform var(--motion-scene) var(--ease-scene);
  }

  .label {
    position: absolute;
    top: 50%;
    left: calc(100% + 0.2vh);
    display: flex;
    flex-direction: column;
    gap: 0.2vh;
    translate: 0 -50%;
    white-space: nowrap;
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
  }

  .label.left {
    left: auto;
    right: calc(100% + 0.2vh);
    text-align: right;
  }

  .name {
    font-size: 1.3vh;
    font-weight: 600;
  }

  .hours {
    font-size: 1.15vh;
    font-weight: 500;
    color: var(--text-dim);
  }

  .spark {
    position: relative;
    width: calc(var(--size) * 3);
    height: calc(var(--size) * 3);
    margin: calc(var(--size) * -1.5);
    will-change: transform;
    animation: spark-drift var(--motion-ambient) var(--ease-in-out) infinite alternate;
  }

  .glint {
    width: 100%;
    height: 100%;
    background: radial-gradient(
      closest-side,
      color-mix(in srgb, var(--color) 75%, white) 0%,
      var(--color) 26%,
      color-mix(in srgb, var(--color) 22%, transparent) 36%,
      color-mix(in srgb, var(--color) 6%, transparent) 62%,
      transparent 100%
    );
    will-change: opacity;
    animation: twinkle var(--motion-twinkle) var(--ease-in-out) infinite;
  }

  @keyframes spark-drift {
    from {
      transform: translate(0, 0);
    }
    to {
      transform: translate(var(--dx), var(--dy));
    }
  }

  /* Uneven steps, so the twinkle reads as light, not a pulse. */
  @keyframes twinkle {
    0%,
    100% {
      opacity: 1;
    }
    35% {
      opacity: 0.55;
    }
    50% {
      opacity: 0.9;
    }
    70% {
      opacity: 0.45;
    }
  }
</style>
