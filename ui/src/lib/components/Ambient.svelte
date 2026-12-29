<script lang="ts">
  import { onMount } from "svelte";
  import { Scene, type ScenePicture } from "../../scenes";
  import { daylight } from "../daylight.svelte";
  import { atBeats } from "../drift";
  import { duration } from "../motion";
  import { settings } from "../settings.svelte";
  import { drawSheet } from "../sheet";
  import { drawSky } from "../sky";
  import { themeById } from "../themes";
  import { stage } from "../stage.svelte";
  import type { Game } from "../types";

  let { games, owned }: { games: Game[]; owned: Game[] } = $props();

  const theme = $derived(themeById(settings.theme));
  /** A shelf's scene has come in by then, and drawn itself. */
  const SCENE_READY_MS = duration.scene + 400;
  /** How much the deepest night darkens the theme. */
  const NIGHT_DEPTH = 0.45;

  // A game's art, a film's, a shelf's scene or a saver covers the whole theme once it has faded in:
  // behind it nothing of the theme moves or is even drawn, and it is back the
  // moment that starts to leave (or a game starts without a scene of its own, the quiet screen comes, or
  // avalon goes away: then the theme shows alone).
  let behind = $state(false);
  $effect(() => {
    const alone = (stage.starting && !stage.startScene) || stage.journey === "space" || stage.journey === "music" || stage.power === "exit" || stage.power === "restart" || stage.power === "shutdown";
    const art = !stage.starting && (stage.artShows || stage.filmShows);
    const saver = stage.journey !== null;
    behind = false;
    if (alone || !(saver || art || stage.sceneShows)) return;
    const covered = setTimeout(() => (behind = true), saver ? duration.sleep : art ? duration.scene : SCENE_READY_MS);
    return () => clearTimeout(covered);
  });
  $effect(() => {
    stage.resting = stage.covered || stage.settled || behind || stage.away;
  });

  let width = $state(window.innerWidth);
  let height = $state(window.innerHeight);
  const night = $derived((1 - daylight.value) * NIGHT_DEPTH);

  // The sky: the field, the lights and the night, drawn as one sheet (sky.ts).
  // The lights drift so slowly that a drawing at every fourth beat shows every
  // step of them; a new theme comes in over the old one at every beat.
  const DRIFT_BEATS = 4;
  let sky: HTMLCanvasElement;
  let looks = [{ theme: themeById(settings.theme), share: 1 }];
  let changing = $state(false);
  let time = 0;
  function paint() {
    const dpr = window.devicePixelRatio || 1;
    drawSky(sky, { width: Math.round(width * dpr), height: Math.round(height * dpr), looks, night, time });
  }
  // Another screen or night: drawn at once, also at rest.
  $effect(paint);
  $effect(() => {
    if (looks.at(-1)!.theme !== theme) {
      looks.push({ theme, share: 0 });
      changing = true;
    }
  });
  $effect(() => {
    if (!changing) return;
    return atBeats(1, (passed) => {
      for (const look of looks) look.share = Math.min(look.share + passed / duration.scene, 1);
      // Those under one that is whole are covered.
      looks = looks.slice(looks.findLastIndex((look) => look.share === 1));
      paint();
      changing = looks.length > 1;
    });
  });
  $effect(() => {
    // Out of sight, or behind another screen, the lights stay where they are.
    if (stage.resting) return;
    return atBeats(DRIFT_BEATS, (passed) => {
      time += passed;
      paint();
    });
  });

  // Settled behind another screen, all of it is one picture, the scene with the
  // sky: the graphics card then lays one sheet under whatever moves in front.
  // Behind games and pictures the scene goes on turning in it: it is small, and
  // thirty of them a second look as smooth as more would, for nothing in it is
  // sharp. Without the scene it stands still, and is made anew when the night
  // deepens or the screen changes. While a new theme comes in there is none.
  let scene = $state<ScenePicture>();
  const settled = $derived(stage.settled && !changing && looks.at(-1)!.theme === theme);
  const SHEET_BEATS = 2;
  function draw(canvas: HTMLCanvasElement, soft: boolean, passed = 0) {
    const dpr = window.devicePixelRatio || 1;
    drawSheet(canvas, Math.round(width * dpr), Math.round(height * dpr), sky, soft ? (scene?.picture(passed) ?? null) : null);
  }
  // The first one ever takes the graphics card a while: it is made while avalon starts, for nobody to see.
  onMount(() => {
    const first = document.createElement("canvas");
    paint();
    draw(first, true);
    createImageBitmap(first).then((made) => made.close());
  });
  function sheet(canvas: HTMLCanvasElement) {
    const redraw = () => draw(canvas, stage.look === "soft");
    paint();
    redraw();
    stage.sheet = canvas;
    // The graphics card was started anew (a driver's update, waking from sleep) and forgot it.
    canvas.addEventListener("contextrestored", redraw);
    return {
      destroy: () => {
        if (stage.sheet === canvas) stage.sheet = null;
      },
    };
  }
  $effect(() => {
    const canvas = stage.sheet;
    if (!canvas || stage.look !== "soft" || stage.covered || behind || stage.away || !stage.front) return;
    let beats = 0;
    return atBeats(SHEET_BEATS, (passed) => {
      time += passed;
      // The lights are as slow here as elsewhere.
      if ((beats += SHEET_BEATS) % DRIFT_BEATS === 0) paint();
      draw(canvas, true, passed);
    });
  });
</script>

<svelte:window bind:innerWidth={width} bind:innerHeight={height} />

<!--
  Avalon's own theme: what is on screen when no game art is. A deep field in
  the theme's colour (themes.ts) with a few large soft lights drifting very
  slowly, in the spirit of the PS2 menu (behind the space scene they are its
  nebulae). It sits behind every view, so it stays continuous when switching
  views. The night darkens it from above, following the clock. On top of it
  lives the scene that shows the games' progress (ui/src/scenes).
-->
<div class="ambient" class:behind class:whole={stage.sheet} aria-hidden="true">
  <canvas class="sky" bind:this={sky}></canvas>
  {#if Scene}
    <div class="scene" class:gone={stage.look === "plain"}>
      <Scene bind:this={scene} {games} {owned} />
    </div>
  {/if}
  {#if settled}
    {#key `${width} ${height} ${night} ${stage.look}`}<canvas class="picture" use:sheet></canvas>{/key}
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
  .whole > :not(.picture) {
    visibility: hidden;
  }

  .sky,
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

  .scene {
    position: absolute;
    inset: 0;
  }
</style>
