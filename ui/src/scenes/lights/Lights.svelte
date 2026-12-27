<script lang="ts">
  import { untrack } from "svelte";
  import { cubicInOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { coverHue, distinctColors, type CoverHue } from "../../lib/colors";
  import { hoursOf } from "../../lib/format";
  import { say } from "../../lib/lang";
  import { duration } from "../../lib/motion";
  import { stage } from "../../lib/stage.svelte";
  import type { Game } from "../../lib/types";
  import { innerHeight, innerWidth } from "svelte/reactivity/window";

  // The lights scene: one small light per game on the home row, in the game's
  // own colour. Its diameter grows with the hours played, and it twinkles softly.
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
    return { x, y: top + v * (roomBottom(x, width, height) - top) };
  }

  /** The lowest a light may sit at `x`: above the row, or down to the floor past its end. */
  function roomBottom(x: number, width: number, height: number) {
    const top = height * EDGE_TOP;
    const floor = height * (1 - EDGE_BOTTOM);
    const shelf = stage.shelf;
    if (!shelf) return floor;
    const past = (x - shelf.right - width * PAST_SHELF) / (width * RAMP);
    const t = smoothstep(Math.min(Math.max(past, 0), 1));
    const aboveShelf = Math.max(shelf.top - height * SHELF_GAP, top);
    return aboveShelf + (floor - aboveShelf) * t;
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

  // While exploring, a light with its name and hours is one box, and no two
  // boxes overlap: lights whose names would collide are nudged apart (or the
  // name moves to the other side) and glide there together with the row. Their
  // slow drift rests meanwhile, so the boxes stay where they were laid out.
  const sparkElements: Record<string, HTMLElement> = {};
  let explored = $state<Record<string, { dx: number; dy: number; left: boolean }>>({});

  $effect(() => {
    const exploring = stage.exploring;
    const list = sparks;
    untrack(() => {
      for (const spark of list) {
        const element = sparkElements[spark.id];
        if (!element) continue;
        for (const animation of element.getAnimations()) {
          if (!(animation instanceof CSSAnimation) || animation.animationName !== "spark-drift") continue;
          if (exploring) animation.pause();
          else animation.play();
        }
      }
      explored = exploring ? layoutLabels(list) : {};
    });
  });

  type Spark = (typeof sparks)[number];
  type Box = { left: number; right: number; top: number; bottom: number };

  // Label metrics, matching the .label styles below (in vh).
  const NAME_VH = 1.3;
  const HOURS_VH = 1.15;
  const LABEL_GAP_VH = 0.2;
  const LINE_HEIGHT = 1.22;
  // Clear space kept around every box.
  const BOX_MARGIN_VH = 0.6;
  const RELAX_STEPS = 150;

  let measuring: CanvasRenderingContext2D | null = null;
  function textWidth(text: string, weight: number, px: number): number {
    measuring ??= document.createElement("canvas").getContext("2d");
    if (!measuring) return text.length * px * 0.6;
    measuring.font = `${weight} ${px}px "Montserrat Variable", sans-serif`;
    return measuring.measureText(text).width;
  }

  function layoutLabels(list: Spark[]) {
    const width = innerWidth.current ?? 0;
    const height = innerHeight.current ?? 0;
    const vh = height / 100;
    const margin = BOX_MARGIN_VH * vh;
    const labelHeight = ((NAME_VH + HOURS_VH) * LINE_HEIGHT + LABEL_GAP_VH) * vh;

    const items = list.map((spark) => {
      // Where the light is right now, its drift included.
      const element = sparkElements[spark.id];
      const drift = element ? new DOMMatrixReadOnly(getComputedStyle(element).transform) : null;
      const x = spark.x + (drift?.m41 ?? 0);
      const y = spark.y + (drift?.m42 ?? 0);
      return {
        id: spark.id,
        x,
        y,
        startX: x,
        startY: y,
        reach: spark.size * 1.5 * vh,
        labelWidth: Math.max(
          textWidth(spark.title, 600, NAME_VH * vh),
          textWidth(spark.hours, 500, HOURS_VH * vh),
        ),
        left: spark.labelLeft,
      };
    });
    type Item = (typeof items)[number];

    const boxOf = (item: Item, left = item.left): Box => {
      const half = Math.max(item.reach, labelHeight / 2);
      const span = item.reach + LABEL_GAP_VH * vh + item.labelWidth;
      return {
        left: (left ? item.x - span : item.x - item.reach) - margin,
        right: (left ? item.x + item.reach : item.x + span) + margin,
        top: item.y - half - margin,
        bottom: item.y + half + margin,
      };
    };
    const overlap = (a: Box, b: Box) =>
      Math.max(0, Math.min(a.right, b.right) - Math.max(a.left, b.left)) *
      Math.max(0, Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top));
    const fits = (box: Box) => box.left >= 0 && box.right <= width;

    // Each name takes the side where it fits and collides least.
    items.forEach((item, index) => {
      const crowd = (left: boolean) =>
        items.slice(0, index).reduce((sum, other) => sum + overlap(boxOf(item, left), boxOf(other)), 0);
      const other = !item.left;
      if (!fits(boxOf(item)) || (fits(boxOf(item, other)) && crowd(other) < crowd(item.left))) {
        item.left = other;
      }
    });

    // Then overlapping boxes push each other apart the shorter way out, and
    // every box stays inside the free room.
    const top = height * EDGE_TOP;
    for (let step = 0; step < RELAX_STEPS; step++) {
      let moved = false;
      for (let i = 0; i < items.length; i++) {
        for (let j = i + 1; j < items.length; j++) {
          const a = boxOf(items[i]);
          const b = boxOf(items[j]);
          const ox = Math.min(a.right, b.right) - Math.max(a.left, b.left);
          const oy = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top);
          if (ox <= 0 || oy <= 0) continue;
          moved = true;
          const [axis, push] = oy <= ox ? (["y", oy] as const) : (["x", ox] as const);
          const way = items[i][axis] <= items[j][axis] ? 1 : -1;
          items[i][axis] -= (push / 2 + 0.5) * way;
          items[j][axis] += (push / 2 + 0.5) * way;
        }
      }
      for (const item of items) {
        const box = boxOf(item);
        if (box.left < 0) item.x -= box.left;
        if (box.right > width) item.x -= box.right - width;
        const half = (box.bottom - box.top) / 2 - margin;
        const lowest = roomBottom(item.x, width, height) - half;
        item.y = Math.max(Math.min(item.y, lowest), top + half);
      }
      if (!moved) break;
    }

    return Object.fromEntries(
      items.map((item) => [item.id, { dx: item.x - item.startX, dy: item.y - item.startY, left: item.left }]),
    );
  }

  function playtimeText(minutes: number): string {
    if (minutes === 0) return say.game.notPlayed;
    return hoursOf(minutes);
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

<!-- Every light is a pre-drawn radial gradient moved only with transform and
     opacity, so it is composited on the GPU and never repaints. -->
{#each sparks as spark (spark.id)}
  <div
    class="place"
    style:transform="translate({spark.x + (explored[spark.id]?.dx ?? 0)}px, {spark.y + (explored[spark.id]?.dy ?? 0)}px)"
    transition:fade={{ duration: duration.kindle, easing: cubicInOut }}
  >
  <div
    class="spark"
    bind:this={sparkElements[spark.id]}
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
      <div class="label" class:left={explored[spark.id]?.left ?? spark.labelLeft}
        in:fade={{ delay: duration.scene, duration: duration.scene }}
        out:fade={{ duration: duration.element }}>
        <span class="name">{spark.title}</span>
        <span class="hours">{spark.hours}</span>
      </div>
    {/if}
  </div>
  </div>
{/each}

<style>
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
