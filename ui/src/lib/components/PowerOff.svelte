<script lang="ts">
  import { onMount } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { play, powerDown } from "../audio";
  import { onAction } from "../input";
  import { say } from "../lang";
  import { duration } from "../motion";
  import type { GoingAway } from "../stage.svelte";
  import Greeting from "./Greeting.svelte";

  // avalon going away, the reverse of waking up: the home screen leaves and
  // the theme's scene goes out (in space the whole system fades out softly);
  // where its last light was "see you soon" and your name come in (or "shutting
  // down", "restarting"), and the night goes black behind it. The shutdown sound plays and every sound fades out.
  // Never shorter than MIN_MS; then `onFinish` closes avalon or turns the
  // computer off.
  interface Props {
    /** Leaving avalon the words fade first; with the computer going off they stay. */
    going: GoingAway;
    /** Who is signed in (Steam), said goodbye to by name when leaving avalon. */
    name: string | null;
    /** The screen is black: the scene behind it can rest. */
    onDark: () => void;
    onFinish: () => void;
  }

  let { going, name, onDark, onFinish }: Props = $props();

  const MIN_MS = 2000;
  /** The line appears as the scene's last light goes out... */
  const LINE_AT_MS = duration.sleep - 400;
  /** ...and the night goes black behind it, over BLACK_MS from here. */
  const BLACK_AT_MS = duration.sleep - 150;
  const BLACK_MS = 900;
  /** The line fading before avalon closes (matches the CSS below). */
  const LINE_OUT_MS = 500;
  /** Sound has faded fully by the end. */
  const SOUND_FADE_S = (MIN_MS + LINE_OUT_MS) / 1000;

  let shown = $state(false);
  let dark = $state(false);
  let done = $state(false);

  // Nothing reacts to input any more.
  $effect(() => onAction(() => {}));

  onMount(() => {
    play("shutdown");
    powerDown(SOUND_FADE_S);
    const timers = [
      setTimeout(() => (shown = true), LINE_AT_MS),
      setTimeout(() => (dark = true), BLACK_AT_MS),
      setTimeout(onDark, BLACK_AT_MS + BLACK_MS),
      setTimeout(() => {
        if (going !== "exit") return onFinish();
        done = true;
        timers.push(setTimeout(onFinish, LINE_OUT_MS));
      }, MIN_MS),
    ];
    return () => timers.forEach(clearTimeout);
  });
</script>

<!-- Fades away if avalon comes back (the computer refused). -->
<div class="power-off" role="status" out:fade={{ duration: duration.scene, easing: cubicOut }}>
  <div class="black" class:dark style:--black="{BLACK_MS}ms"></div>
  <div class="line" class:shown class:done>
    <Greeting line={{ exit: say.power.goodbye, restart: say.power.restarting, shutdown: say.power.shuttingDown }[going]} name={going === "exit" ? name : null} />
  </div>
</div>

<style>
  .power-off {
    position: fixed;
    inset: 0;
    display: grid;
    place-items: center;
    pointer-events: none;
  }

  .black {
    position: absolute;
    inset: 0;
    background: #000;
    opacity: 0;
    transition: opacity var(--black) var(--ease-in-out);
  }

  .dark {
    opacity: 1;
  }

  .line {
    position: relative;
    opacity: 0;
    transform: translateY(0.8vh);
    transition:
      opacity 900ms var(--ease-in-out),
      transform 1400ms var(--ease-out);
  }

  .line.shown {
    opacity: 1;
    transform: none;
  }

  .line.done {
    opacity: 0;
    transition: opacity 500ms var(--ease-in-out);
  }
</style>
