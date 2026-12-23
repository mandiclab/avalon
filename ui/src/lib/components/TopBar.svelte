<script lang="ts">
  import { fade } from "svelte/transition";
  import { imageSources } from "../api";
  import { batteryWatch, isLow } from "../batteries.svelte";
  import { say } from "../lang";
  import { minuteClock } from "../minute.svelte";
  import { duration } from "../motion";
  import type { Profile } from "../types";
  import { cue } from "../audio";
  import { onAction, type Action } from "../input";
  import { TROPHY } from "../shapes";
  import Batteries from "./Batteries.svelte";
  import FallbackImage from "./FallbackImage.svelte";
  import Hints from "./Hints.svelte";

  // Top right of the home screen: the time, then who is playing (Steam name
  // and square picture), the hours they have played over all their games (the
  // hidden ones left out), then their trophies: one for every game with all its
  // achievements. Before them all, a controller whose battery is low. The cursor comes to the trophies from the games on Home (up);
  // A opens their cabinet.
  interface Props {
    profile: Profile | null;
    /** Games with every achievement; null until the games are known. */
    perfect: number | null;
    /** Hours played over every game shown (not hidden); null until the games are known. */
    hours: number | null;
    /** The home screen can be seen (avalon has woken up). */
    ready: boolean;
    /** Stepped away (exploring the scene, which then has the whole screen). */
    hidden: boolean;
    /** The cursor is on the trophies. */
    chosen: boolean;
    onOpen: () => void;
    /** The cursor goes back down. */
    onLeave: () => void;
  }

  let { profile, perfect, hours, ready, hidden, chosen, onOpen, onLeave }: Props = $props();

  $effect(() => {
    if (chosen) return onAction(handle);
  });

  function handle(action: Action) {
    if (action === "confirm") onOpen();
    else if (action === "down" || action === "back") {
      cue("move");
      onLeave();
    } else cue("bump");
  }

  const time = minuteClock();
  const batteries = batteryWatch();
  const low = $derived(batteries.all.filter(isLow));

  // A new trophy since avalon last showed them glints once, when the home
  // screen is there to see it.
  const SEEN_KEY = "avalon.perfect-games";
  let glints = $state(0);
  $effect(() => {
    if (!ready || perfect === null) return;
    const seen = Number(localStorage.getItem(SEEN_KEY) ?? "0");
    if (perfect === seen) return;
    localStorage.setItem(SEEN_KEY, String(perfect));
    if (perfect > seen) glints++;
  });
</script>

<div class="top-bar" class:hidden>
  {#if low.length > 0}
    <div class="batteries" transition:fade={{ duration: duration.element }}><Batteries batteries={low} /></div>
  {/if}
  <span class="time">
    {time.clock}{#if time.period}<span class="period">{time.period}</span>{/if}
  </span>
  {#if profile}
    <span class="divider" aria-hidden="true"></span>
    <span class="name">{profile.name}</span>
    <div class="avatar">
      <FallbackImage sources={imageSources(profile.avatar ? [profile.avatar] : [])} alt="">
        {#snippet fallback()}
          <span class="initial">{profile.name.charAt(0).toUpperCase()}</span>
        {/snippet}
      </FallbackImage>
    </div>
  {/if}
  {#if hours || perfect}
    <!-- The hours over all games, and under them the trophies. -->
    <span class="totals" class:chosen>
      {#if hours}
        <span class="hours" aria-label={say.home.hours(hours)}>{say.number(hours)} h</span>
      {/if}
      {#if perfect}
        <span class="trophies" aria-label={say.home.perfect(perfect)}>
          <span class="cup">
            <!-- A cup, solid white. -->
            <svg class="trophy" viewBox="0 0 24 24" aria-hidden="true">
              <path fill="#fff" d={TROPHY} />
            </svg>
        {#key glints}
          {#if glints > 0}
            <!-- The glint: a four-pointed star that flares at the corner once. -->
            <svg class="glint" viewBox="0 0 24 24" aria-hidden="true">
              <path d="M12 0l1.6 10.4L24 12l-10.4 1.6L12 24l-1.6-10.4L0 12l10.4-1.6z" />
            </svg>
          {/if}
        {/key}
          </span>
          {perfect}
        </span>
      {/if}
      {#if chosen}
        <span class="hint" transition:fade={{ duration: duration.micro }}><Hints hints={[{ button: "confirm", label: say.places.trophies }]} /></span>
      {/if}
    </span>
  {/if}
</div>

<style>
  .top-bar {
    position: fixed;
    top: 4.5vh;
    right: var(--edge);
    display: flex;
    align-items: center;
    gap: 1.6vh;
    font-size: 2.2vh;
    font-weight: 600;
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
    pointer-events: none;
    transition:
      opacity var(--motion-scene) var(--ease-scene),
      transform var(--motion-scene) var(--ease-scene);
  }

  .top-bar.hidden {
    opacity: 0;
    transform: translateY(-1vh);
  }

  .batteries {
    margin-right: 1.2vh;
  }

  .time {
    font-variant-numeric: tabular-nums;
  }

  .period {
    margin-left: 0.5vh;
    font-size: 1.5vh;
    font-weight: 600;
  }

  .divider {
    width: 0.2vh;
    height: 2.6vh;
    background: rgb(255 255 255 / 0.45);
  }

  .avatar {
    position: relative;
    display: grid;
    place-items: center;
    width: 5.6vh;
    height: 5.6vh;
    overflow: hidden;
    background: rgb(255 255 255 / 0.1);
    /* A hairline edge, so a dark picture still reads as a square. */
    outline: 0.12vh solid rgb(255 255 255 / 0.28);
    outline-offset: -0.12vh;
    box-shadow: 0 0.4vh 1.6vh rgb(0 0 0 / 0.45);
  }

  .initial {
    font-size: 2.6vh;
    font-weight: 700;
  }

  .totals {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.3vh;
    font-variant-numeric: tabular-nums;
  }

  .hours {
    font-size: 2vh;
  }

  .trophies {
    display: inline-flex;
    align-items: center;
    gap: 0.5vh;
    font-size: 1.8vh;
  }

  /* The cursor's frame, a little clear of what it is on. */
  .totals {
    position: relative;
    outline: 0.3vh solid transparent;
    outline-offset: 0.8vh;
    transition: outline-color var(--motion-micro) var(--ease-out);
  }

  .totals.chosen {
    outline-color: var(--accent);
  }

  .hint {
    position: absolute;
    top: calc(100% + 2vh);
    right: 0;
  }

  .cup {
    position: relative;
    display: grid;
  }

  .trophy {
    width: 2.3vh;
    height: 2.3vh;
    fill: var(--text);
    filter: drop-shadow(0 0.2vh 0.6vh rgb(0 0 0 / 0.5));
  }

  .glint {
    position: absolute;
    top: -0.9vh;
    right: -0.9vh;
    width: 1.8vh;
    height: 1.8vh;
    fill: #fff;
    opacity: 0;
    animation: glint 1400ms var(--ease-in-out) 500ms both;
  }

  /* Flares up turning a little, then fades as it keeps turning. */
  @keyframes glint {
    0% {
      opacity: 0;
      transform: scale(0.2) rotate(-40deg);
    }
    40% {
      opacity: 1;
      transform: scale(1) rotate(0deg);
    }
    100% {
      opacity: 0;
      transform: scale(0.5) rotate(35deg);
    }
  }
</style>
