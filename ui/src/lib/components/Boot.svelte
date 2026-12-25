<script lang="ts">
  import { onMount } from "svelte";
  import { play, soundDrawn } from "../audio";
  import { onAction } from "../input";
  import { say } from "../lang";
  import { duration } from "../motion";
  import Greeting from "./Greeting.svelte";
  import MadeBy from "./MadeBy.svelte";

  // avalon waking up: on black, for about a second, the mark of who makes it,
  // alone, while everything loads. Then the black lifts to the night sky and its stars, and the
  // name slowly appears with the startup sound.
  // Then the name goes and the theme's scene lights up (`onLeave`), and as it
  // does "welcome back" and your name come in where the name was. They go just
  // before the home screen arrives (`onDone`). The name stays at least MIN_MS,
  // longer only if loading is slower. Coming back from a game that had all the
  // memory (src-tauri/src/sleep.rs) there is no mark, no name and no greeting: only the light.
  interface Props {
    /** The home screen and the scene have what they need. */
    ready: boolean;
    /** Who is signed in (Steam), greeted by name; null greets without one. */
    name: string | null;
    /** Back from a game, not started. */
    back: boolean;
    /** The name is going: the scene lights up. */
    onLeave: () => void;
    /** The scene has lit up and the home screen is there: input may reach it. */
    onDone: () => void;
  }

  let { ready, name, back, onLeave, onDone }: Props = $props();

  const MIN_MS = 1500;
  /** The mark, from its first glimmer until it starts to go, and until it has gone. */
  const MARK_MS = 1050;
  const MARK_OUT_MS = 350;
  /** Drawing the startup sound takes a moment; the name does not wait longer than this for it. */
  const SOUND_WAIT_MS = 400;
  /** "Welcome back" comes in this long after the name starts to go... */
  const GREET_AT_MS = 350;
  /** ...and is gone (GREET_OUT_MS later) just before the home screen arrives. */
  const GREET_OUT_MS = 450;
  const GREET_GONE_MS = duration.wake - duration.arrive;

  let marked = $state(false);
  let lifted = $state(false);
  let shown = $state(false);
  // svelte-ignore state_referenced_locally
  let minimumPassed = $state(back);
  let leaving = $state(false);
  let welcoming = $state(false);
  let greeted = $state(false);

  // Holds every action while showing: nothing underneath reacts yet.
  $effect(() => onAction(() => {}));

  onMount(() => {
    // A frame later, so that what appears starts from its first state.
    if (back) return void requestAnimationFrame(() => (lifted = true));
    const timers: number[] = [];
    const later = (then: () => void, ms: number) => timers.push(window.setTimeout(then, ms));
    // The sound is drawn meanwhile: only that one is waited for, the others are drawn after it.
    const sounds = soundDrawn("startup").then(() => true);
    // In its own letters from the start; they come with avalon, so at once.
    document.fonts.load('600 1em "Montserrat Variable"').finally(() => requestAnimationFrame(() => (marked = true)));
    later(() => (marked = false), MARK_MS);
    later(() => {
      lifted = true;
      later(() => (minimumPassed = true), MIN_MS);
      const wait = new Promise<false>((resolve) => later(() => resolve(false), SOUND_WAIT_MS));
      Promise.race([sounds, wait]).then((loaded) => {
        if (loaded) play("startup");
        requestAnimationFrame(() => (shown = true));
      });
    }, MARK_MS + MARK_OUT_MS);
    return () => timers.forEach(clearTimeout);
  });

  $effect(() => {
    if (!ready || !minimumPassed || leaving) return;
    leaving = true;
    onLeave();
    if (!back) setTimeout(() => (welcoming = true), GREET_AT_MS);
    setTimeout(() => (greeted = true), GREET_GONE_MS - GREET_OUT_MS);
    setTimeout(onDone, duration.wake);
  });
</script>

<div class="boot" aria-hidden="true">
  <div class="black" class:lifted></div>
  <div class="maker" class:marked style:--out="{MARK_OUT_MS}ms"><MadeBy /></div>
  <span class="name" class:shown class:leaving>avalon</span>
  <div class="greeting" class:welcoming class:greeted style:--out="{GREET_OUT_MS}ms">
    <Greeting line={say.power.welcome} {name} />
  </div>
</div>

<style>
  .boot {
    position: fixed;
    inset: 0;
    display: grid;
    place-items: center;
    pointer-events: none;
  }

  /* The name and the greeting take the same place. */
  .boot > :not(.black) {
    grid-area: 1 / 1;
  }

  /* The black lifts slowly to the night sky behind it. */
  .black {
    position: absolute;
    inset: 0;
    background: #000;
    transition: opacity 1200ms var(--ease-in-out);
  }

  .lifted {
    opacity: 0;
  }

  /* It comes out of the dark and goes back into it, without moving. */
  .maker {
    position: relative;
    font-size: 6vh;
    text-shadow: 0 0 3.4vh rgb(255 255 255 / 0.28);
    opacity: 0;
    transition: opacity var(--out) var(--ease-in-out);
  }

  .maker.marked {
    opacity: 1;
    transition: opacity 450ms var(--ease-in-out);
  }

  /* Wide, light letters; the padding balances the trailing letter spacing. */
  .name {
    position: relative;
    padding-left: 0.42em;
    font-size: 6.4vh;
    font-weight: 250;
    letter-spacing: 0.42em;
    color: var(--accent);
    text-shadow: 0 0 3vh rgb(120 160 255 / 0.25);
    opacity: 0;
    transform: scale(0.965);
    transition:
      opacity 900ms var(--ease-in-out),
      transform 2000ms var(--ease-out);
  }

  .name.shown {
    opacity: 1;
    transform: scale(1);
  }

  /* The name steps forward a hair as it goes, into the light of the scene. */
  .name.leaving {
    opacity: 0;
    transform: scale(1.025);
    transition:
      opacity 600ms var(--ease-in-out),
      transform 1100ms var(--ease-out);
  }

  /* "welcome back" rises in softly as the scene lights up, and fades before
     the home screen comes. */
  .greeting {
    position: relative;
    opacity: 0;
    transform: translateY(1vh);
    transition:
      opacity 700ms var(--ease-in-out),
      transform 1200ms var(--ease-out);
  }

  .greeting.welcoming {
    opacity: 1;
    transform: none;
  }

  .greeting.greeted {
    opacity: 0;
    transition: opacity var(--out) var(--ease-in-out);
  }
</style>
