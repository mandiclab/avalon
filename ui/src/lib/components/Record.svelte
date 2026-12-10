<script lang="ts" module>
  // The drawing, on a grid where the sleeve is 100 square: the record a 7"
  // single (its big hole) coming out of the sleeve on the right, the tonearm's
  // pivot above right of it.
  const CENTER = { x: 128, y: 50 };
  /** The arm swung away, its needle on the first groove, on the last (degrees). */
  const REST = -22;
  const FIRST = 0;
  const LAST = 16;
  /** A new song: the arm lifts away, the records change, the arm sets down. */
  const LIFT_MS = 350;
  const SWAP_MS = 900;
  const SET_MS = 1500;
  /** Catching up with a song moved by hand (seek, pause). */
  const CATCH_MS = 300;

  /** The arm's turn now, read off the element whatever is animating it. */
  function angleOf(element: Element): number {
    const matrix = new DOMMatrix(getComputedStyle(element).transform);
    return (Math.atan2(matrix.b, matrix.a) * 180) / Math.PI;
  }
</script>

<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { imageSources } from "../api";
  import { media, positionNow, type NowPlaying, type Tags } from "../media.svelte";
  import type { Game } from "../types";
  import FallbackImage from "./FallbackImage.svelte";

  // What is playing, drawn like everything else in avalon: thin white lines.
  // On the left the song's sleeve, square: the picture inside the song, else
  // its game's art blurred under the game's logo. Out of it on the right a
  // white 7" single, turning slowly while the song plays, and over it the
  // tonearm, its needle travelling from the first groove to the last as the
  // song plays. A new song changes all of it like an automatic turntable: the
  // arm lifts away, the record goes back into its sleeve, the next one comes
  // out of the next sleeve, and the arm sets itself down at the start.
  // Sized by --size, the sleeve's side; the whole is twice as wide.
  let { now, game, tags }: { now: NowPlaying; game: Game | undefined; tags: Tags | undefined } = $props();

  const picture = $derived(tags?.picture && media.source ? media.source.picture(now.file) : null);

  let arm: SVGGElement;
  let armFor: string | null = null;

  $effect(() => {
    const { file, duration, playing } = now;
    const changed = armFor !== file;
    armFor = file;
    // Where the needle is in the song `ms` from now.
    const angle = (ms: number) => {
      if (!duration) return FIRST;
      const part = Math.min((positionNow(now) + (playing ? ms / 1000 : 0)) / duration, 1);
      return FIRST + (LAST - FIRST) * part;
    };
    const left = duration && playing ? Math.max((duration - positionNow(now)) * 1000, 0) : 0;
    const land = changed ? SET_MS : CATCH_MS;
    const steps: [number, number, string][] = [[0, angleOf(arm), changed ? "ease-out" : "ease-in-out"]];
    if (changed) steps.push([LIFT_MS, REST, "linear"], [SWAP_MS, REST, "cubic-bezier(0.33, 1, 0.68, 1)"]);
    steps.push([land, angle(land), "linear"]);
    if (left > land) steps.push([left, LAST, "linear"]);
    const total = steps[steps.length - 1][0];
    const animation = arm.animate(
      steps.map(([at, turn, easing]) => ({ offset: at / total, transform: `rotate(${turn}deg)`, easing })),
      { duration: total, fill: "forwards" },
    );
    return () => {
      // Kept where it got to, so the next move starts from there.
      try {
        animation.commitStyles();
      } catch {
        // Already gone from the page.
      }
      animation.cancel();
    };
  });

  // The record comes out of its sleeve and goes back into it; the sleeve's
  // picture changes with it.
  function slide(_node: Element, { delay = 0 }: { delay?: number } = {}) {
    return {
      delay,
      duration: SWAP_MS - LIFT_MS,
      easing: cubicOut,
      css: (t: number, u: number) => `opacity: ${t}; transform: translateX(${u * -34}%)`,
    };
  }

  function change(_node: Element, { delay = 0 }: { delay?: number } = {}) {
    return { delay, duration: SWAP_MS - LIFT_MS, easing: cubicOut, css: (t: number) => `opacity: ${t}` };
  }
</script>

<div class="deck" class:playing={now.playing}>
  <svg class="layer" viewBox="0 0 200 100" aria-hidden="true">
    {#key now.file}
      <g class="record" in:slide={{ delay: LIFT_MS }} out:slide>
        <g class="disc">
          <!-- The vinyl, a breath of white; two grooves; the label round the big hole. -->
          <circle class="vinyl" cx={CENTER.x} cy={CENTER.y} r="47" />
          <circle class="groove" cx={CENTER.x} cy={CENTER.y} r="38" />
          <circle class="groove" cx={CENTER.x} cy={CENTER.y} r="29" />
          <path class="label" fill-rule="evenodd" d="M128 33a17 17 0 1 0 0.01 0zM128 41a9 9 0 1 1-0.01 0z" />
          <!-- Light on one side, so the turning can be seen. -->
          <path class="shine" d="M153 17a41.5 41.5 0 0 1 16 21" />
        </g>
      </g>
    {/key}
  </svg>

  <div class="sleeve">
    {#key now.file}
      <div class="art" in:change={{ delay: LIFT_MS }} out:change>
        {#if picture}
          <FallbackImage sources={[picture]} />
        {:else if game}
          <div class="blurred"><FallbackImage sources={imageSources(game.artwork.hero)} /></div>
          <div class="logo"><FallbackImage sources={imageSources(game.artwork.logo)} /></div>
        {/if}
      </div>
    {/key}
  </div>

  <svg class="layer" viewBox="0 0 200 100" aria-hidden="true">
    <g bind:this={arm} class="arm" style:transform="rotate({REST}deg)">
      <!-- The counterweight behind the pivot, the arm, the headshell at its end. -->
      <path d="M189.9 3.4l2.3-5.5M186.1 12.6L158 80" />
      <path class="weight" d="M198.2-6.1l-7.3-3.1-2.3 5.5 7.3 3.1z" />
      <path d="M160.3 81l-4.6-2-3.1 7.4 4.6 2z" />
    </g>
    <circle class="pivot" cx="188" cy="8" r="5" />
    <circle class="spindle" cx="188" cy="8" r="1.6" />
  </svg>
</div>

<style>
  .deck {
    position: relative;
    width: calc(var(--size) * 2);
    height: var(--size);
  }

  .layer {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    overflow: visible;
  }

  .disc {
    transform-box: view-box;
    transform-origin: 128px 50px;
    animation: turn 9s linear infinite;
    animation-play-state: paused;
  }

  .playing .disc {
    animation-play-state: running;
  }

  .vinyl {
    fill: rgb(255 255 255 / 0.1);
    stroke: var(--text);
    stroke-width: 1.6;
  }

  .groove {
    fill: none;
    stroke: var(--text);
    stroke-width: 0.8;
    opacity: 0.35;
  }

  .label {
    fill: var(--text);
  }

  .shine {
    fill: none;
    stroke: var(--text);
    stroke-width: 1.6;
    stroke-linecap: round;
    opacity: 0.8;
  }

  /* The sleeve is in front: the record slides in and out behind it. */
  .sleeve {
    position: absolute;
    inset: 0 auto 0 0;
    width: var(--size);
    overflow: hidden;
    background: #000;
    box-shadow: 0.6vh 0 1.6vh rgb(0 0 0 / 0.45);
  }

  .art,
  .blurred,
  .logo {
    position: absolute;
    inset: 0;
  }

  .blurred {
    inset: -12%;
    filter: blur(calc(var(--size) * 0.05)) brightness(0.7);
  }

  .logo {
    inset: 16%;
  }

  .logo :global(img) {
    object-fit: contain;
  }

  .arm {
    transform-box: view-box;
    transform-origin: 188px 8px;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .weight {
    fill: var(--text);
  }

  .pivot {
    fill: #000;
    stroke: var(--text);
    stroke-width: 1.6;
  }

  .spindle {
    fill: var(--text);
  }

  @keyframes turn {
    to {
      transform: rotate(1turn);
    }
  }
</style>
