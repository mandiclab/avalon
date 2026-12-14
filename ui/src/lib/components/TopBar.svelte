<script lang="ts">
  import { imageSources } from "../api";
  import { friends, online } from "../friends.svelte";
  import { settings } from "../settings.svelte";
  import type { Profile } from "../types";
  import { DIAMOND } from "../shapes";
  import FallbackImage from "./FallbackImage.svelte";

  // Top right of the home screen: the time, then who is playing (Steam name
  // and square picture), the hours they have played over all their games (the
  // hidden ones left out), then their diamonds: one for every game with all its
  // achievements, like platinum trophies. With Steam friends turned on, before
  // the time: how many of them are online.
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
  }

  let { profile, perfect, hours, ready, hidden }: Props = $props();

  let now = $state(new Date());

  // Ticks on the minute, not every second: nothing else on the screen moves for it.
  $effect(() => {
    let timer: ReturnType<typeof setTimeout>;
    const tick = () => {
      now = new Date();
      timer = setTimeout(tick, 60_000 - (Date.now() % 60_000) + 50);
    };
    tick();
    return () => clearTimeout(timer);
  });

  const time = $derived.by(() => {
    const hours = now.getHours();
    const minutes = String(now.getMinutes()).padStart(2, "0");
    if (settings.clock24) return { clock: `${String(hours).padStart(2, "0")}:${minutes}`, period: "" };
    return { clock: `${hours % 12 || 12}:${minutes}`, period: hours < 12 ? "AM" : "PM" };
  });

  // A new diamond since avalon last showed them glints once, when the home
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
  {#if settings.friends && friends.list}
    {@const count = online(friends.list).length}
    <span class="friends" aria-label="{count} friends online">
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7zM2.5 20c0-3.6 2.9-6 6.5-6s6.5 2.4 6.5 6M15.5 4.5a3.5 3.5 0 0 1 0 6.3M18 14.3c2 .7 3.5 2.8 3.5 5.7" />
      </svg>
      {count}
    </span>
    <span class="divider" aria-hidden="true"></span>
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
    <!-- The hours over all games, and under them the diamonds. -->
    <span class="totals">
      {#if hours}
        <span class="hours" aria-label="{hours} hours played">{hours.toLocaleString("en-US")} h</span>
      {/if}
      {#if perfect}
        <span class="diamonds" aria-label="{perfect} perfect games">
          <span class="gem">
            <!-- A diamond, solid white. -->
            <svg class="diamond" viewBox="0 0 24 24" aria-hidden="true">
              <path fill="#fff" d={DIAMOND} />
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

  .friends {
    display: inline-flex;
    align-items: center;
    gap: 0.8vh;
    font-variant-numeric: tabular-nums;
  }

  .friends svg {
    width: 2.6vh;
    height: 2.6vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.8;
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

  .diamonds {
    display: inline-flex;
    align-items: center;
    gap: 0.5vh;
    font-size: 1.8vh;
  }

  .gem {
    position: relative;
    display: grid;
  }

  .diamond {
    width: 2vh;
    height: 2vh;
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
