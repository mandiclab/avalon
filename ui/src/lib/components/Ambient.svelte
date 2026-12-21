<script lang="ts">
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import { Scene, type ScenePicture } from "../../scenes";
  import { daylight } from "../daylight.svelte";
  import { drift } from "../drift";
  import { duration, easing } from "../motion";
  import { settings } from "../settings.svelte";
  import { drawStill } from "../still";
  import { themeById } from "../themes";
  import { stage } from "../stage.svelte";
  import type { Game } from "../types";

  let { games, owned }: { games: Game[]; owned: Game[] } = $props();

  const theme = $derived(themeById(settings.theme));
  /** The lights, each on its own way and at its own pace: the main glow, a smaller and fainter one, and one low on the screen. */
  const LIGHTS = [
    { from: "translate(-28vw, -22vh) scale(1)", to: "translate(14vw, -6vh) scale(1.15)", pace: 1 },
    { from: "translate(30vw, -18vh) scale(0.7)", to: "translate(6vw, 10vh) scale(0.85)", pace: 1.3 },
    { from: "translate(-10vw, 34vh) scale(0.8)", to: "translate(24vw, 26vh) scale(0.95)", pace: 1.6 },
  ];
  /** A shelf's scene has come in by then, and drawn itself. */
  const SCENE_READY_MS = duration.scene + 400;
  /** How much the deepest night darkens the theme. */
  const NIGHT_DEPTH = 0.45;

  // A game's art or a shelf's scene covers the whole theme once it has faded in:
  // behind it nothing of the theme moves or is even drawn, and it is back the
  // moment that starts to leave (or a game starts, or avalon goes away: then
  // the theme shows alone).
  let behind = $state(false);
  $effect(() => {
    const alone = stage.starting || stage.power === "exit" || stage.power === "shutdown";
    const art = stage.artShows;
    behind = false;
    if (alone || !(art || stage.sceneShows)) return;
    const covered = setTimeout(() => (behind = true), art ? duration.scene : SCENE_READY_MS);
    return () => clearTimeout(covered);
  });
  $effect(() => {
    stage.resting = stage.covered || behind || stage.away;
  });

  // Settled behind another screen, all of it is one picture: the graphics card
  // then lays one sheet under whatever moves in front, not eight. The picture is
  // made anew when the night deepens or the screen changes, and while a new
  // theme comes in there is none.
  let scene = $state<ScenePicture>();
  let lights = $state<HTMLElement[]>([]);
  let width = $state(window.innerWidth);
  let height = $state(window.innerHeight);
  const night = $derived((1 - daylight.value) * NIGHT_DEPTH);
  let arrived = $state.raw(themeById(settings.theme));
  $effect(() => {
    const next = theme;
    const come = setTimeout(() => (arrived = next), duration.scene);
    return () => clearTimeout(come);
  });
  const settled = $derived(stage.settled && arrived === theme);
  const draw = (canvas: HTMLCanvasElement, soft: boolean) =>
    drawStill(canvas, { width, height, theme, lights, scene: soft ? (scene?.picture() ?? null) : null, night });
  // The first one ever takes the graphics card a while: it is made while avalon starts, for nobody to see.
  onMount(() => {
    const first = document.createElement("canvas");
    draw(first, true);
    createImageBitmap(first).then((made) => made.close());
  });
  function still(canvas: HTMLCanvasElement) {
    draw(canvas, stage.look === "soft");
    stage.still = canvas;
    return {
      destroy: () => {
        if (stage.still === canvas) stage.still = null;
      },
    };
  }

  // A new theme comes in over the old one, which stays whole beneath it until
  // it is covered, so the screen never dims on the way.
  const hold = (_node: Element) => ({ duration: duration.scene });
</script>

<svelte:window bind:innerWidth={width} bind:innerHeight={height} />

<!--
  Avalon's own theme: what is on screen when no game art is. A deep field in
  the theme's colour (themes.ts) with a few large soft lights drifting very
  slowly, in the spirit of the PS2 menu (behind the space scene they are its
  nebulae). It sits behind every view, so it stays continuous when switching
  views. The night darkens it from above, following the clock. On top of it
  lives the scene that shows the games' progress (ui/src/scenes).

  Every light is a pre-drawn radial gradient moved only with transform and
  opacity, so the drift is composited on the GPU and never repaints. A new
  theme only swaps what is inside the lights, so they drift on undisturbed.
-->
<div class="ambient" class:behind class:still={stage.still} aria-hidden="true">
  {#key theme}
    <div
      class="field"
      style:--near={theme.field[0]}
      style:--middle={theme.field[1]}
      style:--far={theme.field[2]}
      in:fade={{ duration: duration.scene }}
      out:hold
    ></div>
  {/key}
  {#each LIGHTS as { from, to, pace }, i (i)}
    <!-- Out of sight, or behind another screen, they stay where they are. -->
    <div
      class="light"
      bind:this={lights[i]}
      use:drift={{ from, to, duration: duration.ambient * pace, easing: easing.inOut, paused: stage.resting }}
    >
      {#key theme}
        <div class="glow" style:--light={theme.lights[i]} transition:fade={{ duration: duration.scene }}></div>
      {/key}
    </div>
  {/each}
  <div class="night" style:opacity={night}></div>
  {#if Scene}
    <div class="scene" class:gone={stage.look === "plain"}>
      <Scene bind:this={scene} {games} {owned} />
    </div>
  {/if}
  {#if settled}
    {#key `${width} ${height} ${night} ${stage.look}`}<canvas class="picture" use:still></canvas>{/key}
  {/if}
</div>

<style>
  .ambient {
    position: fixed;
    inset: 0;
    overflow: hidden;
    background: var(--bg);
  }

  /* Covered whole by a game's art or a shelf's scene: not drawn at all, which is half of the graphics card's work. */
  .behind {
    visibility: hidden;
  }

  /* All of it is in the picture. */
  .still > :not(.picture) {
    visibility: hidden;
  }

  .picture {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }

  /* Behind what is set or read there are only the theme's colours. */
  .scene {
    transition: opacity var(--motion-soften) var(--ease-scene);
  }

  .gone {
    opacity: 0;
  }

  .scene,
  .field,
  .glow,
  .night {
    position: absolute;
    inset: 0;
  }

  .field {
    background: radial-gradient(120% 90% at 30% 20%, var(--near) 0%, var(--middle) 55%, var(--far) 100%);
  }

  /* Each light: the theme's colour fading out to its edge. */
  .glow {
    background: radial-gradient(closest-side, rgb(var(--light)), transparent 100%);
  }

  /* The night: it deepens and lifts over the hours, a step a minute too small to see. (A transition over that minute
     would never end, and keep the whole screen being drawn.) */
  .night {
    background: #000;
  }

  .light {
    position: absolute;
    width: 90vmax;
    height: 90vmax;
    left: calc(50% - 45vmax);
    top: calc(50% - 45vmax);
    will-change: transform;
  }
</style>
