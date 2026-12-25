<script lang="ts">
  import { play } from "../audio";
  import { duration, easing } from "../motion";
  import type { Way } from "../input";
  import type { Case } from "../shelfThemes.svelte";
  import type { Game } from "../types";
  import BoxTile from "./BoxTile.svelte";
  import Cover from "./Cover.svelte";
  import { imageSources } from "../api";

  // The shelf spun like a wheel: its games rush by, one after another and round
  // again, slow down, and the one in the middle comes halfway out.
  // While they rush, what is seen is one picture of them all, smeared sideways;
  // it gives way to the games themselves as they slow down. So however fast it
  // goes, two layers are all that moves, and the compositor moves them.
  interface Props {
    games: Game[];
    /** Whose turn it is in the middle at first, and at the end. */
    from: number;
    to: number;
    way: Way;
    /** What the games stand in. */
    box?: Case | null;
    /** One tile and the gap after it, and the room the row has to each side of the middle (vh). */
    step: number;
    side: number;
    /** It has stopped. */
    landed: boolean;
    pulsing: string | null;
    onLand: () => void;
  }

  let { games, from, to, way, box, step, side, landed, pulsing, onLand }: Props = $props();

  /** Games that go by. */
  const TURNS = 36;
  /** The share of the time after which the picture begins to clear, and until which. */
  const CLEARS = [0.4, 0.68] as const;
  /** Curve of `easing.scene`: how much of the way is left by a share of the time. */
  const left = (time: number) => (1 - time) ** 3;
  const COVER_VH = 30;
  /** The picture is this much smaller than what it stands for: smeared, that is not seen. */
  const SMALLER = 4;
  /** The smear: each game this many times over, all of them together this wide (a share of a tile). */
  const [TIMES, SMEARED] = [16, 0.45];

  const beside = $derived(Math.ceil(side / step) + 1);
  const round = (at: number) => games[((at % games.length) + games.length) % games.length];
  /** The game at a place along the way: those it sets off from, then, unseen in the rush, on to those it ends among. */
  const at = (place: number) => round(way * (place < TURNS / 2 ? place : place - TURNS) + (place < TURNS / 2 ? from : to));
  const first = $derived(Math.floor(TURNS - TURNS * left(CLEARS[0])) - beside);
  const clear = $derived(Array.from({ length: TURNS + beside - first + 1 }, (_, i) => first + i));
  /** Where a place is along the row (vh): what is flicked to the right comes from the left. */
  const along = (place: number) => -way * place * step;
  const slid = (place: number) => `translateX(${way * place * step}vh)`;

  /** The games themselves come once it is already going: what it takes to make them is not seen then. */
  const MADE_MS = 250;
  let made = $state(false);
  $effect(() => {
    const timer = setTimeout(() => (made = true), MADE_MS);
    return () => clearTimeout(timer);
  });

  let strip: HTMLElement;
  let picture = $state<HTMLCanvasElement>();

  $effect(() => {
    const lasts = duration.spin;
    const moves = strip.animate([{ transform: slid(0) }, { transform: slid(TURNS) }], { duration: lasts, easing: easing.scene });
    const clears = picture?.animate([{ opacity: 1 }, { opacity: 1, offset: CLEARS[0] }, { opacity: 0, offset: CLEARS[1] }, { opacity: 0 }], { duration: lasts });
    // A tick for each that passes the middle.
    let timer = 0;
    let passed = 0;
    const began = performance.now();
    const tick = () => {
      passed += 1;
      if (passed > 1) play("move");
      if (passed >= TURNS) return;
      timer = window.setTimeout(tick, began + lasts * (1 - Math.cbrt(1 - passed / TURNS)) - performance.now());
    };
    tick();
    let gone = false;
    moves.finished.then(
      () => gone || onLand(),
      () => {},
    );
    return () => {
      gone = true;
      clearTimeout(timer);
      moves.cancel();
      clears?.cancel();
    };
  });

  /** All of them in one row, smeared. */
  function smear(canvas: HTMLCanvasElement) {
    const tall = Math.round((window.innerHeight * COVER_VH) / 100 / SMALLER);
    const wide = (step / COVER_VH) * tall;
    const spread = wide * SMEARED;
    const one = new OffscreenCanvas(Math.ceil(wide + spread), tall);
    const over = one.getContext("2d")!;
    const places = Array.from({ length: TURNS + 2 * beside + 1 }, (_, i) => i - beside);
    canvas.height = tall;
    canvas.width = Math.ceil(places.length * wide);
    const paint = canvas.getContext("2d")!;
    let here = true;
    places.forEach((place, i) => {
      const image = new Image();
      image.decoding = "async";
      image.src = imageSources(at(place).artwork.cover)[0] ?? "";
      // To the right the later ones stand further to the left.
      const x = (way > 0 ? places.length - 1 - i : i) * wide;
      image.decode().then(
        () => {
          if (!here) return;
          over.clearRect(0, 0, one.width, tall);
          for (let k = 0; k < TIMES; k++) {
            // The mean of all so far.
            over.globalAlpha = 1 / (k + 1);
            over.drawImage(image, (k / (TIMES - 1)) * spread, 0, wide * 0.92, tall);
          }
          paint.drawImage(one, x - spread / 2, 0);
        },
        () => {},
      );
    });
    return { destroy: () => (here = false) };
  }
</script>

<div class="wheel" class:landed style:--step="{step}vh">
  <div class="strip" bind:this={strip} style:transform={slid(TURNS)}>
    <canvas bind:this={picture} use:smear style:width="{(TURNS + 2 * beside + 1) * step}vh" style:left="{way > 0 ? along(TURNS + beside) : along(-beside)}vh"></canvas>
    {#each made ? clear : [] as place (place)}
      {@const game = at(place)}
      {@const chosen = place === TURNS}
      <div class="place" class:chosen style:left="{along(place)}vh" style:width="{step}vh">
        <div class="stand">
          {#if box}
            <BoxTile {game} {box} focused={chosen && landed} pulsing={chosen && game.id === pulsing} />
          {:else}
            <Cover {game} focused={chosen && landed} pulsing={chosen && game.id === pulsing} />
          {/if}
        </div>
      </div>
    {/each}
  </div>
</div>

<style>
  .wheel {
    position: absolute;
    top: 0;
    /* What is at 0 stands in the middle of the screen. */
    left: calc(50% - var(--step) / 2);
    height: var(--cover-height);
  }

  .strip {
    position: absolute;
    top: 0;
    left: 0;
    height: 100%;
    will-change: transform;
  }

  canvas {
    position: absolute;
    top: 0;
    z-index: 1;
    height: 100%;
    opacity: 0;
    pointer-events: none;
  }

  .place {
    position: absolute;
    top: 0;
    display: flex;
    align-items: flex-end;
    justify-content: center;
    height: 100%;
    transition: opacity var(--motion-scene) var(--ease-scene);
  }

  .landed .place:not(.chosen) {
    opacity: 0.45;
  }

  .stand {
    display: flex;
    transition: transform var(--motion-scene) var(--ease-glide);
  }

  .chosen {
    z-index: 2;
  }

  /* Halfway out of the shelf. */
  .landed .chosen .stand {
    transform: translateY(-11vh);
  }
</style>
