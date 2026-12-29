<script module lang="ts">
  /** With "turns": which picture it is, and the song it was for. */
  let turn = 0;
  let last: string | null = null;
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import { cubicInOut, sineInOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import SongCover from "../../lib/components/SongCover.svelte";
  import { atBeats } from "../../lib/drift";
  import { songName, tagsOf, type Tags } from "../../lib/media.svelte";
  import { songs, songSource } from "../../lib/media/songs.svelte";
  import { duration } from "../../lib/motion";
  import { settings } from "../../lib/settings.svelte";
  import { themeById } from "../../lib/themes";
  import { createCalm } from "./calm";
  import { createEar, SAMPLES } from "./ear";
  import type { Picture } from "./gl";
  import { ridges } from "./ridges";
  import { silk } from "./silk";
  import { listen, samples, stopListening } from "./sound";

  // What the quiet screen shows while the user's own songs play, or always if
  // that was chosen: the music itself, in light, over the theme's sky. Which
  // picture of it, Settings says. With no song it moves calmly by itself.
  // A new song says its name for a moment, where the player stands on Home.

  const PICTURES = [silk, ridges];
  /** How long one comes in, once the one before it has gone (s). */
  const COME_S = 2.4;
  const GO_S = 1.6;
  const MAX_STEP_S = 0.05;
  const NAMED_MS = 6000;
  /** Paused for this long, it no longer waits for the song; and how slowly it begins to move by itself, and stops (s). */
  const WAITS_S = 20;
  const CALM_IN_S = 5;
  const CALM_OUT_S = 1.5;

  let canvas: HTMLCanvasElement;
  const wanted = () => (settings.songPicture === "turns" ? turn : settings.songPicture === "ridges" ? 1 : 0);

  const now = $derived(songs.now);
  const plays = $derived(now?.playing ? now.file : null);
  let tags = $state<Tags>();
  let named = $state(false);
  let seen: string | null = null;
  $effect(() => {
    if (!plays || plays === seen) return;
    const first = seen === null;
    seen = plays;
    if (last !== null && last !== plays) turn = (turn + 1) % PICTURES.length;
    last = plays;
    // The one it came with has been on for a while: only the next ones say their names.
    if (first) return;
    let current = true;
    tagsOf(plays, songSource).then((read) => {
      if (!current) return;
      tags = read;
      named = true;
    });
    const quiet = setTimeout(() => (named = false), NAMED_MS);
    return () => {
      current = false;
      named = false;
      clearTimeout(quiet);
    };
  });

  onMount(() => {
    const gl = canvas.getContext("webgl2", { antialias: false });
    if (!gl) return;
    let shown: { i: number; picture: Picture; share: number } = { i: wanted(), picture: PICTURES[wanted()](gl), share: 0 };
    const rate = listen();
    const ear = createEar(rate);
    const calm = createCalm(rate);
    // It came with no song: there is none to wait for.
    let still = plays ? 0 : WAITS_S;
    let calmness = 0;
    const heard = new Float32Array(SAMPLES);
    let time = 0;
    const stop = atBeats(1, (passed) => {
      const dt = Math.min(passed / 1000, MAX_STEP_S);
      time += dt;
      const [width, height] = [innerWidth, innerHeight].map((side) => Math.round(side * devicePixelRatio));
      if (canvas.width !== width || canvas.height !== height) Object.assign(canvas, { width, height });
      gl.viewport(0, 0, width, height);
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT);
      samples(heard);
      still = plays ? 0 : still + dt;
      calmness = Math.min(1, Math.max(0, calmness + (still >= WAITS_S ? dt / CALM_IN_S : -dt / CALM_OUT_S)));
      calm(heard, calmness, dt);
      ear.hear(heard, dt);
      const next = wanted();
      const going = shown.i !== next;
      shown.share = Math.min(1, shown.share + (going ? -dt / GO_S : dt / COME_S));
      if (shown.share <= 0) shown = { i: next, picture: PICTURES[next](gl), share: 0 };
      shown.picture.draw({ width, height, time, dt, ear, theme: themeById(settings.theme), going, share: sineInOut(shown.share) });
    });
    return () => {
      stop();
      stopListening();
      gl.getExtension("WEBGL_lose_context")?.loseContext();
    };
  });
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>
{#if named && now}
  <div class="song" transition:fade={{ duration: duration.sleep, easing: cubicInOut }}>
    <div class="cover"><SongCover {now} game={undefined} {tags} source={songSource} /></div>
    <div>
      <div class="title">{songName(now.file, tags)}</div>
      <div class="artist">{tags?.artist ?? ""}</div>
    </div>
  </div>
{/if}

<style>
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }

  /* As the player stands on Home (MiniPlayer). */
  .song {
    position: absolute;
    top: 4.5vh;
    left: var(--edge);
    display: flex;
    gap: 2.4vh;
    line-height: 1.3;
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
  }

  .cover {
    --size: 12vh;
  }

  .title {
    padding-top: 1vh;
    font-size: 2.6vh;
    font-weight: 600;
  }

  .artist {
    font-size: 2vh;
    font-weight: 500;
    opacity: 0.75;
  }
</style>
