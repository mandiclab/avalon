<script lang="ts" module>
  import { BACK_AT, BACK_MS, CHANGE, LIFT_MS, meeting, OUT_AT, OUT_MS } from "../changer";

  // The drawing, on a grid where the sleeve is 100 square: the record a
  // single coming out of the sleeve on the right, the tonearm's
  // pivot above right of it.
  /** The arm swung away, its needle on the first groove, on the last (degrees). */
  const REST = -22;
  const FIRST = 0;
  const LAST = 17;

  /** The sleeve's picture changes while the record is inside. */
  const ART_AT = BACK_AT + BACK_MS * 0.4;
  const ART_MS = 420;
  /** The first song (the player appearing): the record comes out at once, the arm already up. */
  const ENTER_MS = 200;
  /** When the arm starts down and when it lands after appearing (after a change: CHANGE). */
  const ENTER = meeting(ENTER_MS);
  /** Catching up with a song moved by hand (seek, pause). */
  const CATCH_MS = 300;
  /** The record turns once in this long at full speed; it takes this long to come up to it and to stop (ms). */
  const TURN_MS = 9000;
  const SPIN_UP_MS = 1400;
  const SPIN_DOWN_MS = 2000;
  /** The arm's moves, lifting and setting down: quick away, then a long soft settle (expo out). */
  const EXPO = "cubic-bezier(0.16, 1, 0.3, 1)";

  /** The arm's turn now, read off the element whatever is animating it. */
  function angleOf(element: Element): number {
    const matrix = new DOMMatrix(getComputedStyle(element).transform);
    return (Math.atan2(matrix.b, matrix.a) * 180) / Math.PI;
  }
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import { cubicInOut, cubicOut } from "svelte/easing";
  import { imageSources } from "../api";
  import { heard, media, positionNow, type NowPlaying, type Tags } from "../media.svelte";
  import type { Game } from "../types";
  import FallbackImage from "./FallbackImage.svelte";
  import TrimmedImage from "./TrimmedImage.svelte";

  // What is playing, drawn like everything else in avalon: white lines. On
  // the left the song's sleeve, square: the picture inside the song, else its
  // game's art blurred under the game's logo. Out of it on the right a see-
  // through white single, grooved all over like a real one, the song's
  // picture (else its game's cover) on its label. It turns slowly while the
  // song plays, coming up to speed and slowing to a stop like a real platter;
  // over it the tonearm, its needle travelling from the first groove to the
  // last as the song plays, on the song's own time.
  // Sized by --size, the sleeve's side; the whole is twice as wide.
  interface Props {
    now: NowPlaying;
    game: Game | undefined;
    tags: Tags | undefined;
    /** The music was already on when it appeared: it is there as it is (the record turning, the needle on its groove), not brought out. */
    settled?: boolean;
  }

  let { now, game, tags, settled: settledProp = false }: Props = $props();
  const settled = untrack(() => settledProp);

  const picture = $derived(tags?.picture && media.source ? media.source.picture(now.file) : null);

  // The first record is the one it appeared with: it comes in with the player
  // (or, settled, is just there). Counted, not timed: a busy moment can hold
  // the first record's entrance back past any time limit.
  let firstIn = true;

  let arm: SVGGElement;
  let armFor: string | null = settled ? untrack(() => now.file) : null;
  /** The change the arm is going through: when it began, and its times. */
  let change = { at: settled ? -Infinity : 0, times: ENTER };
  /** Settled, the arm starts on its groove instead of swinging there. */
  let placed = settled;

  $effect(() => {
    const { file, duration, playing } = now;
    if (armFor !== file) change = { at: performance.now(), times: armFor === null ? ENTER : CHANGE };
    armFor = file;
    const since = performance.now() - change.at;
    const { down, lands } = change.times;
    // Where the needle is in the song `ms` from now.
    const angle = (ms: number) => {
      if (!duration) return FIRST;
      const part = Math.min((positionNow(now) + (playing ? ms / 1000 : 0)) / duration, 1);
      return FIRST + (LAST - FIRST) * part;
    };
    // Each step: when (ms from now), the turn, and how it moves on to the next.
    const steps: [number, number, string][] = [];
    const from = placed ? angle(0) : angleOf(arm);
    placed = false;
    if (since < lands) {
      // Still changing: up, waiting, down, all on the change's own time.
      steps.push([0, from, since < down ? EXPO : "linear"]);
      if (since < LIFT_MS && from !== REST) steps.push([LIFT_MS - since, REST, "linear"]);
      if (since < down) steps.push([down - since, REST, EXPO]);
      steps.push([lands - since, angle(lands - since), "linear"]);
    } else {
      steps.push([0, from, EXPO], [CATCH_MS, angle(CATCH_MS), "linear"]);
    }
    const [landed, turn] = steps[steps.length - 1];
    const left = duration && playing ? Math.max((duration - positionNow(now)) * 1000, 0) : 0;
    if (left > landed && turn < LAST) steps.push([left, LAST, "linear"]);
    const total = Math.max(steps[steps.length - 1][0], 1);
    const animation = arm.animate(
      steps.map(([at, rotation, easing]) => ({ offset: at / total, transform: `rotate(${rotation}deg)`, easing })),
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

  // The record goes back into its sleeve once the arm is up; the next one
  // comes out after it.
  function back(_node: Element) {
    return {
      delay: BACK_AT,
      duration: BACK_MS,
      easing: cubicInOut,
      css: (t: number, u: number) => `opacity: ${Math.min(t * 1.6, 1)}; transform: translateX(${u * -72}%)`,
    };
  }

  function out(_node: Element) {
    const first = firstIn;
    firstIn = false;
    if (settled && first) return { duration: 0 };
    return {
      delay: first ? ENTER_MS : OUT_AT,
      duration: OUT_MS,
      easing: cubicOut,
      css: (t: number, u: number) => `opacity: ${Math.min(t * 1.6, 1)}; transform: translateX(${u * -72}%)`,
    };
  }

  // The record comes up to speed when the song plays and slows to a stop when
  // it pauses. One that comes out while the music is on comes out already
  // turning, like a changer's platter that never stops. Only the look: the
  // needle and the music keep the song's own time.
  function spin(node: HTMLElement, playing: boolean) {
    const turning = node.animate([{ transform: "rotate(0turn)" }, { transform: "rotate(1turn)" }], {
      duration: TURN_MS,
      iterations: Infinity,
    });
    // At a standstill it is paused, never left at a rate of 0: the browser can
    // drop such a turn back to its start for a frame (the label jumps upright
    // and back). Coming up to speed it starts from a crawl, never from 0.
    const CRAWL = 0.001;
    const still = () => {
      turning.pause();
      turning.playbackRate = CRAWL;
    };
    if (!playing) still();
    let frame = 0;
    const toward = (on: boolean) => {
      cancelAnimationFrame(frame);
      const from = turning.playState === "paused" ? 0 : turning.playbackRate;
      const goal = on ? 1 : 0;
      const span = (on ? SPIN_UP_MS : SPIN_DOWN_MS) * Math.abs(goal - from);
      if (on && turning.playState === "paused") turning.play();
      const start = performance.now();
      const step = (time: number) => {
        const t = span > 0 ? Math.min(Math.max((time - start) / span, 0), 1) : 1;
        const rate = from + (goal - from) * cubicInOut(t);
        if (t === 1 && goal === 0) return still();
        turning.playbackRate = Math.max(rate, CRAWL);
        if (t < 1) frame = requestAnimationFrame(step);
      };
      frame = requestAnimationFrame(step);
    };
    toward(playing);
    return {
      update: toward,
      destroy() {
        cancelAnimationFrame(frame);
        turning.cancel();
      },
    };
  }

  // The new picture comes in over the old one, which stays whole beneath it.
  function artIn(_node: Element) {
    return { delay: ART_AT, duration: ART_MS, easing: cubicInOut, css: (t: number) => `opacity: ${t}; z-index: 1` };
  }

  function artOut(_node: Element) {
    return { duration: ART_AT + ART_MS, css: () => "z-index: 0" };
  }
</script>

<div class="deck">
  {#key now.file}
    <div class="record" in:out|global out:back|global>
      <div class="vinyl"></div>
      <div class="grooves"></div>
      <div class="sheen"></div>
      <!-- The label: the song's picture, else its game's cover, round the spindle hole. -->
      <div class="label" use:spin={heard(now)}>
        {#if picture}
          <FallbackImage sources={[picture]} />
        {:else if game}
          <FallbackImage sources={imageSources(game.artwork.cover)} />
        {/if}
      </div>
    </div>
  {/key}

  <div class="sleeve">
    {#key now.file}
      <div class="art" in:artIn out:artOut>
        {#if picture}
          <FallbackImage sources={[picture]} />
        {:else if game}
          <div class="blurred"><FallbackImage sources={imageSources(game.artwork.hero)} /></div>
          <div class="logo"><TrimmedImage sources={imageSources(game.artwork.logo)} alt={game.title} /></div>
        {:else if tags}
          <!-- A song with no picture at all: a plain sleeve with a note. -->
          <svg class="plain" viewBox="0 0 24 24" aria-hidden="true"><path d="M9 17.5V6l9-2v11.5M9 17.5a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0zM18 15.5a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0z" /></svg>
        {/if}
      </div>
    {/key}
  </div>

  <svg class="arm-layer" viewBox="0 0 200 100" aria-hidden="true">
    <g bind:this={arm} class="arm" style:transform="rotate({REST}deg)">
      <!-- The counterweight behind the pivot, the arm, the headshell at its end. -->
      <!-- Both lines end at the pivot's ring, so nothing crosses it. -->
      <path d="M190.7 1.5L191.7-0.9M185.3 14.5L158 80" />
      <path class="weight" d="M199.4-5.6l-8.8-3.7-2.8 6.6 8.8 3.7z" />
      <path class="head" d="M160.8 80.2l-5.5-2.3-3.7 8.8 5.5 2.3z" />
    </g>
    <circle class="pivot" cx="188" cy="8" r="6" />
    <circle class="spindle" cx="188" cy="8" r="2" />
  </svg>
</div>

<style>
  .deck {
    position: relative;
    width: calc(var(--size) * 2);
    height: var(--size);
    /* One unit of the drawing: the sleeve is 100 across. */
    --unit: calc(var(--size) / 100);
  }

  /* The record: centred at (128, 50), 47 across its radius. */
  .record {
    position: absolute;
    left: calc(var(--unit) * 81);
    top: calc(var(--unit) * 3);
    width: calc(var(--unit) * 94);
    height: calc(var(--unit) * 94);
  }

  .vinyl,
  .grooves,
  .sheen {
    position: absolute;
    inset: 0;
    border-radius: 50%;
  }

  .vinyl {
    background: rgb(255 255 255 / 0.07);
    border: calc(var(--unit) * 1.6) solid var(--text);
  }

  /* Grooves all over, from the run-out by the label to the rim, each a soft
     fine line. */
  .grooves {
    --groove: calc(var(--unit) * 1.9);
    background: repeating-radial-gradient(
      circle,
      transparent 0,
      transparent calc(var(--groove) * 0.45),
      rgb(255 255 255 / 0.3) calc(var(--groove) * 0.7),
      transparent var(--groove)
    );
    mask: radial-gradient(circle closest-side, transparent 40%, #000 41%, #000 93%, transparent 94%);
  }

  /* Light lying across it, still while the record turns, as on a real one. */
  .sheen {
    background: conic-gradient(
      from 290deg,
      transparent 0deg,
      rgb(255 255 255 / 0.16) 28deg,
      transparent 56deg,
      transparent 180deg,
      rgb(255 255 255 / 0.1) 208deg,
      transparent 236deg
    );
    mask: radial-gradient(circle closest-side, transparent 39%, #000 40%, #000 96%, transparent 97%);
  }

  /* 18 across its radius, the spindle hole 2.5, a fine white rim round it. */
  .label {
    position: absolute;
    inset: calc(var(--unit) * 29);
    overflow: hidden;
    border-radius: 50%;
    background: rgb(255 255 255 / 0.12);
    border: calc(var(--unit) * 0.9) solid var(--text);
    mask: radial-gradient(circle closest-side, transparent 13%, #000 14.5%);
  }

  /* The sleeve is in front: the record slides in and out behind it. */
  .sleeve {
    position: absolute;
    inset: 0 auto 0 0;
    width: var(--size);
    overflow: hidden;
    background: #000;
    box-shadow: calc(var(--unit) * 6) 0 calc(var(--unit) * 16) rgb(0 0 0 / 0.45);
  }

  .art,
  .blurred,
  .logo {
    position: absolute;
    inset: 0;
  }

  .plain {
    width: 100%;
    height: 100%;
    padding: 28%;
    fill: none;
    stroke: var(--text);
    stroke-width: 1;
    background: linear-gradient(135deg, #1b2340, #0a0d18);
  }

  .blurred {
    inset: -12%;
    filter: blur(calc(var(--size) * 0.05)) brightness(0.7);
  }

  .logo {
    inset: 11%;
  }

  .arm-layer {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    overflow: visible;
  }

  .arm {
    transform-box: view-box;
    transform-origin: 188px 8px;
    fill: none;
    stroke: var(--text);
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .weight,
  .head {
    fill: var(--text);
  }

  .pivot {
    fill: none;
    stroke: var(--text);
    stroke-width: 2;
  }

  .spindle {
    fill: var(--text);
  }
</style>
