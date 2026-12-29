<script lang="ts" module>
  /** What of it can be chosen. */
  export type Part = "open" | "seek" | "close" | "previous" | "play" | "next" | "pin" | "loud";
</script>

<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import type { TransitionConfig } from "svelte/transition";
  import SiteIcon from "../browser/SiteIcon.svelte";
  import { say } from "../lang";
  import { clock, positionNow, songName, tagsOf, type Tags } from "../media.svelte";
  import { duration } from "../motion";
  import { homePin, type Player } from "../players.svelte";
  import { shownMoment } from "../seeking.svelte";
  import { settings } from "../settings.svelte";
  import { HOUSE, NEXT, PAUSE, PLAY, PREVIOUS } from "../shapes";
  import type { Game } from "../types";
  import ButtonGlyph from "./ButtonGlyph.svelte";
  import FallbackImage from "./FallbackImage.svelte";
  import Progress from "./Progress.svelte";
  import SongCover from "./SongCover.svelte";
  import Speaker from "./Speaker.svelte";

  // The one player in the View menu, for whatever is open to be heard. On top
  // the signs of all that is, the shown one with its name, between the bumpers
  // that go through them; under it that one: its picture and names, how far it
  // is and where it is to go on from, its buttons, and how loud it is itself.
  interface Props {
    players: Player[];
    player: Player;
    /** Which way it was come to from the one before: 1 or -1. */
    way: 1 | -1;
    focus: Part | null;
    games: Map<string, Game>;
  }

  let { players, player, way, focus, games }: Props = $props();

  const pinned = $derived(settings[homePin(player.id)]);
  const song = $derived("song" in player.what ? player.what : null);
  const told = $derived("song" in player.what ? null : player.what);
  const game = $derived(song?.song.game ? games.get(song.song.game) : undefined);
  const file = $derived(song?.song.file);
  const source = $derived(song?.source);
  let tags = $state<Tags | undefined>();
  $effect(() => {
    tags = undefined;
    if (!file) return;
    let current = true;
    tagsOf(file, source).then((read) => current && (tags = read));
    return () => (current = false);
  });
  const title = $derived(song ? (song.song.title ?? songName(song.song.file, tags)) : told!.title);
  const line = $derived(song ? ((song.song.title ? null : tags?.artist) ?? game?.title ?? "") : told!.line);

  const moment = $derived(shownMoment(player));
  // The times under the line tick each second while it plays.
  let tick = $state(0);
  $effect(() => {
    if (!moment.playing) return;
    const timer = setInterval(() => tick++, 1000);
    return () => clearInterval(timer);
  });
  const elapsed = $derived.by(() => {
    void tick;
    return positionNow(moment);
  });

  const buttons: Partial<Record<Part, Element>> = $state({});
  /** A button of it, pressed in a little as the controller's is. */
  export function press(part: Part) {
    buttons[part]?.animate([{ transform: "scale(1)" }, { transform: "scale(0.88)", offset: 0.3 }, { transform: "scale(1)" }], { duration: 240, easing: "ease-out" });
  }

  const arrive = (_node: Element): TransitionConfig => ({
    duration: duration.element,
    easing: cubicOut,
    css: (t, u) => `opacity: ${t}; transform: translateX(${way * u * 2.4}vh)`,
  });
</script>

{#snippet signOf({ sign, site }: Player)}
  {#if site}<SiteIcon {site} plain />{:else}<svg viewBox="0 0 24 24" aria-hidden="true"><path d={sign} /></svg>{/if}
{/snippet}

{#snippet button(part: Part, label: string, path: string, there = true)}
  <span class="button framed pane {part}" data-spot={part} class:focused={focus === part} class:missing={!there} class:on={part === "pin" && pinned} aria-label={label} role="img">
    <svg bind:this={buttons[part]} viewBox="0 0 24 24" aria-hidden="true"><path d={path} /></svg>
  </span>
{/snippet}

<section class="card">
  <div class="signs">
    {#if players.length > 1}<ButtonGlyph button="previous" />{/if}
    {#each players as one (one.id)}
      <span class="sign" class:on={one.id === player.id}>
        <span class="own">{@render signOf(one)}</span>
        {#if one.id === player.id}<span class="which">{one.name}</span>{/if}
      </span>
    {/each}
    {#if players.length > 1}<span class="last"><ButtonGlyph button="next" /></span>{/if}
  </div>

  {#key player.id}
    <div class="shown" in:arrive>
      <div class="open framed pane" class:focused={focus === "open"} data-spot="open">
        <span class="picture" class:wide={told?.wide}>
          {#if song}
            <SongCover now={song.song} {game} {tags} source={song.source} />
          {:else if told}
            {#key told.pictures.join()}
              <FallbackImage sources={told.pictures} alt="" onSeen={told.onSeen}>
                {#snippet fallback()}<span class="mark">{@render signOf(player)}</span>{/snippet}
              </FallbackImage>
            {/key}
          {/if}
        </span>
        <span class="about">
          <span class="title">{title}</span>
          <span class="line">{line}</span>
        </span>
      </div>
      <div class="timeline framed pane" class:focused={focus === "seek"} data-spot={player.seek && "seek"} aria-label={say.film.seek}>
        <div data-slide><Progress now={moment} /></div>
        <div class="times">
          <span>{clock(elapsed)}</span>
          {#if moment.duration}<span>{clock(moment.duration)}</span>{/if}
        </div>
      </div>
      <div class="buttons">
        {#if player.close}{@render button("close", player.close.label, "M5.5 5.5l13 13M18.5 5.5l-13 13")}{/if}
        {@render button("previous", say.viewMenu.previous, PREVIOUS, !!player.previous)}
        {@render button("play", player.playing ? say.viewMenu.pause : say.viewMenu.play, player.playing ? PAUSE : PLAY)}
        {@render button("next", say.viewMenu.next, NEXT, !!player.next)}
        {@render button("pin", pinned ? say.shelves.unpin : say.shelves.pin, HOUSE)}
      </div>
      <div class="loud framed pane" class:focused={focus === "loud"} data-spot="loud" aria-label={say.common.volume}>
        <Speaker level={player.volume.level} />
        <div class="level" data-slide><div style:transform="scaleX({player.volume.level})"></div></div>
      </div>
    </div>
  {/key}
</section>

<style>
  .card {
    position: relative;
    height: 31.4vh;
    overflow: hidden;
    background: rgb(255 255 255 / 0.07);
  }

  .signs {
    display: flex;
    align-items: center;
    gap: 1.9vh;
    height: 5vh;
    padding: 0 1.6vh;
    font-size: 1.75vh;
    font-weight: 600;
  }

  .sign {
    display: inline-flex;
    align-items: center;
    gap: 0.8vh;
    min-width: 2.3vh;
    opacity: 0.45;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .on {
    opacity: 1;
  }

  .which {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  svg {
    fill: none;
    stroke: var(--text);
    stroke-width: 1.5;
  }

  .own {
    flex: none;
    width: 2.3vh;
    height: 2.3vh;
    font-size: 2vh;
  }

  .own svg,
  .mark svg {
    display: block;
    width: 100%;
    height: 100%;
  }

  .last {
    display: flex;
    margin-left: auto;
  }

  .shown {
    position: absolute;
    inset: 5vh 0 0;
  }

  .open {
    position: relative;
    display: flex;
    align-items: center;
    gap: 1.6vh;
    height: 9.8vh;
    padding: 0 1.6vh 0 0.7vh;
    margin: 0 0.9vh;
  }

  .picture {
    --size: 8.4vh;
    display: grid;
    flex: none;
    place-items: center;
    width: 8.4vh;
    height: 8.4vh;
    overflow: hidden;
    background: rgb(0 0 0 / 0.35);
  }

  /* The picture of a film or a video is a wide one. */
  .wide {
    width: 14.4vh;
  }

  .picture :global(img) {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .mark {
    width: 4vh;
    height: 4vh;
    font-size: 2.8vh;
  }

  .about {
    display: grid;
    gap: 0.4vh;
    min-width: 0;
  }

  .title,
  .line {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .title {
    font-size: 2.05vh;
    font-weight: 600;
    line-height: 1.25;
  }

  .line {
    font-size: 1.7vh;
    font-weight: 500;
    line-height: 1.25;
    opacity: 0.65;
  }

  .timeline {
    position: absolute;
    top: 10vh;
    left: 0.9vh;
    right: 0.9vh;
    height: 4.6vh;
    padding: 0.8vh 0.9vh 0;
    box-sizing: border-box;
    --dot: 1vh;
    --line: 0.36vh;
  }

  .times {
    display: flex;
    justify-content: space-between;
    margin-top: 0.4vh;
    font-size: 1.55vh;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    opacity: 0.65;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .focused .times {
    opacity: 1;
  }

  .buttons {
    position: absolute;
    right: 1.2vh;
    bottom: 6.1vh;
    left: 1.2vh;
    display: flex;
    justify-content: center;
    gap: 1.6vh;
  }

  .button {
    position: relative;
    display: grid;
    place-items: center;
    width: 5.2vh;
    height: 5.2vh;
  }

  .button svg {
    width: 2.4vh;
    height: 2.4vh;
    fill: var(--text);
    stroke: none;
  }

  .play svg {
    width: 3.2vh;
    height: 3.2vh;
  }

  .close {
    position: absolute;
    left: 0;
  }

  .pin {
    position: absolute;
    right: 0;
  }

  /* An empty house, and a full one while the player stands on Home. */
  .pin svg {
    width: 2.4vh;
    height: 2.4vh;
    fill: transparent;
    stroke: var(--text);
    stroke-width: 1.8;
    transition: fill var(--motion-element) var(--ease-out);
  }

  .pin.on svg {
    fill: var(--text);
  }

  .close svg {
    width: 2.2vh;
    height: 2.2vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.8;
  }

  .missing svg {
    opacity: 0.3;
  }

  .loud {
    position: absolute;
    right: 0.9vh;
    bottom: 0.9vh;
    left: 0.9vh;
    display: flex;
    align-items: center;
    gap: 1.4vh;
    height: 4.4vh;
    padding: 0 0.9vh;
  }

  .loud > :global(svg) {
    flex: none;
    width: 2.3vh;
    height: 2.3vh;
  }

  .level {
    flex: 1;
    /* As much room after it as the sign takes before it: it is in the middle. */
    margin-right: 3.7vh;
    height: 0.36vh;
    overflow: hidden;
    background: rgb(255 255 255 / 0.25);
  }

  .level > div {
    height: 100%;
    background: var(--text);
    transform-origin: 0 50%;
    transition: transform var(--motion-micro) var(--ease-out);
  }
</style>
