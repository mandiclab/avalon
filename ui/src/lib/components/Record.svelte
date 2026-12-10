<script lang="ts">
  import { imageSources } from "../api";
  import { positionNow, type NowPlaying } from "../media.svelte";
  import type { Game } from "../types";
  import FallbackImage from "./FallbackImage.svelte";

  // What is playing, as a 7" single on a turntable: the record turns at 45
  // while the song plays, its label the game's cover; the tonearm swings onto
  // the first groove when a song starts and, as the song plays, the needle
  // travels in to the last one. Sized by the surrounding --size (the record's
  // diameter); the arm reaches a quarter beyond it on the right.
  let { now, game }: { now: NowPlaying; game: Game | undefined } = $props();

  /** The arm swung away, on the first groove, on the last one (degrees). */
  const REST = -22;
  const FIRST = 0;
  const LAST = 20;
  /** Swinging onto the record when a song starts. */
  const SWING_MS = 700;

  let arm: SVGGElement;
  let swungFor: string | null = null;

  $effect(() => {
    const { duration, playing, file } = now;
    const at = duration ? Math.min(positionNow(now) / duration, 1) : 0;
    const angle = (part: number) => `rotate(${FIRST + (LAST - FIRST) * part}deg)`;
    const left = duration ? (duration - positionNow(now)) * 1000 : 0;
    // A new song: the arm comes over from its rest first.
    const swing = swungFor !== file;
    swungFor = file;
    const keyframes: Keyframe[] = [];
    if (swing) keyframes.push({ transform: `rotate(${REST}deg)`, easing: "cubic-bezier(0.33, 1, 0.68, 1)" });
    keyframes.push({ transform: angle(at), easing: "linear" });
    if (playing && left > 0) keyframes.push({ transform: angle(1) });
    if (keyframes.length === 1) keyframes.push(keyframes[0]);
    const total = (swing ? SWING_MS : 0) + (playing ? left : 0);
    if (swing && keyframes.length === 3) keyframes[1].offset = SWING_MS / total;
    const animation = arm.animate(keyframes, { duration: Math.max(total, 1), fill: "forwards" });
    return () => animation.cancel();
  });
</script>

<div class="deck" class:playing={now.playing}>
  <div class="record">
    <div class="disc">
      <div class="label">
        {#if game}
          <FallbackImage sources={imageSources(game.artwork.cover)} />
        {/if}
      </div>
    </div>
    <!-- Light on the vinyl: it stays where it is while the record turns under it. -->
    <div class="sheen"></div>
  </div>
  <svg class="arm-layer" viewBox="0 0 125 100" aria-hidden="true">
    <g bind:this={arm} class="arm">
      <path class="tube" d="M112 8L97 50l-4 12" />
      <path class="head" d="M89.5 60.5l7 2.6-2.4 6.4-7-2.6z" />
      <path class="tube" d="M112 8l3-8" />
    </g>
    <circle class="pivot" cx="112" cy="8" r="5" />
  </svg>
</div>

<style>
  .deck {
    position: relative;
    width: calc(var(--size) * 1.25);
    height: var(--size);
  }

  .record {
    position: absolute;
    inset: 0 auto 0 0;
    width: var(--size);
    border-radius: 50%;
    /* The big hole of a single. */
    mask-image: radial-gradient(circle, transparent 10.5%, #000 11%);
    box-shadow: 0 0.6vh 1.8vh rgb(0 0 0 / 0.5);
  }

  .disc {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    border-radius: 50%;
    background:
      radial-gradient(circle, transparent 46%, rgb(255 255 255 / 0.05) 46.5%, transparent 47.5%),
      repeating-radial-gradient(circle, #121212 0 0.9%, #1b1b1b 0.9% 1.6%),
      #111;
    animation: turn 1333ms linear infinite;
    animation-play-state: paused;
    will-change: transform;
  }

  .playing .disc {
    animation-play-state: running;
  }

  .label {
    width: 42%;
    height: 42%;
    overflow: hidden;
    border-radius: 50%;
    background: #6b6b6b;
  }

  .sheen {
    position: absolute;
    inset: 0;
    border-radius: 50%;
    background: conic-gradient(
      from 20deg,
      transparent 0deg,
      rgb(255 255 255 / 0.1) 30deg,
      transparent 70deg,
      transparent 180deg,
      rgb(255 255 255 / 0.07) 215deg,
      transparent 250deg
    );
    mask-image: radial-gradient(circle, transparent 22%, #000 23%);
  }

  .arm-layer {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    overflow: visible;
    filter: drop-shadow(0 0.3vh 0.5vh rgb(0 0 0 / 0.6));
  }

  .arm {
    transform-box: view-box;
    transform-origin: 112px 8px;
    transform: rotate(-22deg);
  }

  .tube {
    fill: none;
    stroke: var(--text);
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .head,
  .pivot {
    fill: var(--text);
  }

  @keyframes turn {
    to {
      transform: rotate(1turn);
    }
  }
</style>
