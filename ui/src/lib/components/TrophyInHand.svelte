<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import { played } from "../format";
  import { onAction, steer, takeSteering, type Action } from "../input";
  import { onPadsRead, pads } from "../input/pads";
  import { say } from "../lang";
  import { duration, textRise } from "../motion";
  import { stage } from "../stage.svelte";
  import type { Story } from "../trophy/engraving";
  import { make, type Made, type Metal, type Studio } from "../trophy/studio";
  import type { Game } from "../types";

  // A trophy taken in the hands: the right stick (or the left, or a finger on
  // the touchpad) turns it, the triggers bring it nearer, A turns its back and
  // comes near enough to read it, and A again shows the whole of it.
  interface Props {
    game: Game;
    story: Story;
    metal: Metal;
    studio: Studio;
    /** Its back is being read. */
    reading: boolean;
    onStep: (by: 1 | -1) => void;
    onOptions: () => void;
    onBack: () => void;
  }

  let { game, story, metal, studio, reading = $bindable(), onStep, onOptions, onBack }: Props = $props();

  /** Where it is held: how far it is turned and tipped (radians), how near, and how far down to its block it is looked at. */
  const FRONT = { turn: -0.42, tilt: 0.04, near: 1, aim: 0 };
  const BACK = { turn: Math.PI, tilt: 0, near: 2.25, aim: 1 };
  const ROUND = Math.PI * 2;
  const TILT = { least: -1.55, most: 1.2 };
  const NEAR = { least: 0.8, most: 3 };
  /** Reading ends once it is held further away than this. */
  const READS_FROM = 1.6;
  /** Radians a second: by itself until it is touched, and by a stick pushed all the way. */
  const PACE = { itself: 0.35, across: 3, up: 2 };
  /** Radians for a finger across the whole touchpad. */
  const SLIDE = 3.6;
  /** Radians for a pixel, by mouse or finger. */
  const DRAG = 0.007;
  const SWING_MS = 900;
  const MOST_STEP_S = 0.05;

  let canvas: HTMLCanvasElement;
  let [width, height] = $state([0, 0]);
  let made = $state.raw<Made | null>(null);

  /** Nobody sees it, or a menu or its game's page is over it. */
  const resting = $derived(stage.away || stage.covered || stage.page !== null);

  const at = { ...FRONT };
  let time = 0;
  let speed = 0;
  let touched = false;
  /** On its way to its back or its front. */
  let swing: { from: typeof FRONT; to: typeof FRONT; passed: number } | null = null;

  // The one before stays in the hands until this one is there.
  $effect(() => {
    let there = true;
    const [one, its, of] = [game, story, metal];
    make(one, its, of, 2, () => there).then(
      (own) => {
        if (!own || !there) return;
        if (made) studio.drop(made);
        Object.assign(at, FRONT);
        [swing, speed, touched, reading] = [null, 0, false, false];
        made = own;
      },
      () => {},
    );
    return () => (there = false);
  });
  $effect(() => () => void (made && studio.drop(made)));

  $effect(() => {
    if (!made || !width) return;
    const one = made;
    const sharp = Math.min(window.devicePixelRatio || 1, 2);
    canvas.width = Math.round(width * sharp);
    canvas.height = Math.round(height * sharp);
    studio.draw(one, canvas, { ...at, time });
    if (resting) return;
    let before = performance.now();
    let frame = requestAnimationFrame(function draw(now) {
      frame = requestAnimationFrame(draw);
      move(Math.min((now - before) / 1000, MOST_STEP_S));
      before = now;
      studio.draw(one, canvas, { ...at, time });
    });
    return () => cancelAnimationFrame(frame);
  });

  function move(seconds: number) {
    time += seconds * 1000;
    const hands = steer();
    const across = Math.max(-1, Math.min(1, hands.x + hands.turn));
    const up = Math.max(-1, Math.min(1, hands.y - hands.tilt));
    if (across || up || hands.zoom) handled();
    if (swing) {
      swing.passed += seconds * 1000;
      const done = Math.min(swing.passed / SWING_MS, 1);
      const eased = 1 - (1 - done) ** 4;
      for (const way of ["turn", "tilt", "near", "aim"] as const) at[way] = swing.from[way] + (swing.to[way] - swing.from[way]) * eased;
      if (done === 1) swing = null;
      return;
    }
    speed += (across * PACE.across - speed) * Math.min(seconds * 7, 1);
    turnBy((touched ? speed : PACE.itself) * seconds, up * PACE.up * seconds);
    at.near = clamp(at.near * (1 + hands.zoom * 1.4 * seconds), NEAR);
    if (reading && (at.near < READS_FROM || across || up)) reading = false;
    // Looked at as a whole again.
    if (!reading) at.aim -= at.aim * Math.min(seconds * 4, 1);
  }

  /** Someone took hold of it: it does nothing by itself any more. */
  function handled() {
    touched = true;
    swing = null;
  }

  function turnBy(across: number, up: number) {
    at.turn += across;
    at.tilt = clamp(at.tilt + up, TILT);
  }

  const clamp = (value: number, { least, most }: { least: number; most: number }) => Math.min(Math.max(value, least), most);

  /** Round to its back, from near; and again: the whole of it, from the front. */
  function turnRound() {
    touched = true;
    speed = 0;
    reading = !reading;
    const round = Math.round(at.turn / ROUND) * ROUND;
    const to = reading ? BACK : FRONT;
    swing = { from: { ...at }, to: { ...to, turn: round + to.turn + (reading ? 0 : ROUND) }, passed: 0 };
  }

  // A finger on the touchpad turns it as if it lay under it.
  $effect(() => {
    if (resting) return;
    const reached = new Map(pads().map((pad) => [pad.id, pad.touch.slid]));
    return onPadsRead(() => {
      for (const { id, touch } of pads()) {
        const [x, y] = reached.get(id) ?? touch.slid;
        reached.set(id, touch.slid);
        const [across, down] = [touch.slid[0] - x, touch.slid[1] - y];
        if (!across && !down) continue;
        handled();
        reading = false;
        turnBy(across * SLIDE, down * SLIDE);
      }
    });
  });

  let held = false; // By the mouse.
  function drag(event: PointerEvent) {
    if (!held) return;
    handled();
    reading = false;
    turnBy(event.movementX * DRAG, event.movementY * DRAG);
  }

  $effect(() => {
    const stop = onAction(handle);
    const release = takeSteering("hands");
    return () => {
      release();
      stop();
    };
  });

  function handle(action: Action) {
    switch (action) {
      case "confirm":
        cue("move");
        return turnRound();
      case "previous":
      case "next":
        return onStep(action === "next" ? 1 : -1);
      case "options":
        return onOptions();
      case "back":
        return onBack();
      default:
        cue("bump");
    }
  }

  const hours = $derived(played(game.playtime ?? 0));
</script>

<svelte:window onpointerup={() => (held = false)} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="hands" transition:fade={{ duration: duration.element, easing: cubicOut }} onpointerdown={() => (held = true)} onpointermove={drag}>
  <canvas bind:this={canvas} bind:clientWidth={width} bind:clientHeight={height}></canvas>
  {#key game.id}
    <dl class:reading in:textRise>
      {#if story.day}
        <div><dt>{say.trophies.completed}</dt><dd>{story.day}</dd></div>
      {/if}
      <div><dt>{say.trophies.played}</dt><dd>{hours.value}<em>{hours.unit}</em></dd></div>
      <div><dt>{say.common.achievements}</dt><dd>{say.number(story.achievements)}</dd></div>
      {#if story.rarest}
        <div><dt>{say.trophies.rarestOf(story.rarest.percent)}</dt><dd class="words">{story.rarest.name}</dd></div>
      {/if}
    </dl>
  {/key}
</div>

<style>
  .hands {
    position: fixed;
    inset: 0;
    touch-action: none;
    background: radial-gradient(64vh 64vh at 38% 46%, rgb(200 214 255 / 0.2), transparent), rgb(3 5 14 / 0.5);
  }

  canvas {
    position: absolute;
    top: 0;
    left: 0;
    width: 76vw;
    height: 100vh;
  }

  dl {
    position: absolute;
    top: 50%;
    right: var(--edge);
    width: 44vh;
    margin: 0;
    translate: 0 -46%;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  /* Its back says it all. */
  dl.reading {
    opacity: 0;
  }

  dl div {
    margin-top: 4.4vh;
  }

  dt {
    font-size: 2vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.65);
  }

  dd {
    margin: 0.7vh 0 0;
    font-size: 5.4vh;
    font-weight: 300;
    line-height: 1.05;
    font-variant-numeric: tabular-nums;
  }

  em {
    margin-left: 0.6vh;
    font-size: 2.5vh;
    font-style: normal;
    font-weight: 500;
  }

  .words {
    font-size: 3.2vh;
    font-weight: 500;
  }
</style>
