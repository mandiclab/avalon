<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { cubicInOut, cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { web } from "../browser/playing.svelte";
  import SiteIcon from "../browser/SiteIcon.svelte";
  import { cue } from "../audio";
  import { onceReleased } from "../input";
  import { say } from "../lang";
  import { clock, heard, media, positionNow, songName, tagsOf, type Tags } from "../media.svelte";
  import { duration } from "../motion";
  import { homePin, openPlayers, type Player } from "../players.svelte";
  import { land, seekBy, shownMoment } from "../seeking.svelte";
  import { settings } from "../settings.svelte";
  import { NEXT, PAUSE, PLAY, PREVIOUS } from "../shapes";
  import type { Game } from "../types";
  import ButtonGlyph from "./ButtonGlyph.svelte";
  import FallbackImage from "./FallbackImage.svelte";
  import Progress from "./Progress.svelte";
  import SongCover from "./SongCover.svelte";

  // Top left, while a game's music (or an addon's) plays: the song's cover. The
  // user's own songs are only in the left menu. A new song opens it out for a
  // few seconds with its title and artist; then it is just the cover again. Left of it, Y tells for a moment what it does
  // (Continue, then Pause / Play) when a song starts and when it is pressed.
  //
  // Pinned to Home it stands there with its names beside it all the while, and
  // goes when that stops: for the user's songs and a site out of sight, and
  // apart from those for the music of the games. At the foot of the cover is how
  // far it is. Over it are signs only, no buttons: the bumpers go to the song
  // before and the next, and held they go along this one; Y pauses and plays.
  // Each sign answers when its button is pressed.
  interface Props {
    games: Map<string, Game>;
    /** The screen has room for it (Home, a game's page). */
    shown: boolean;
    /** Home is seen: there it may be pinned. */
    home: boolean;
  }

  let { games, shown, home }: Props = $props();

  const OPEN_MS = 4000;
  const HINT_MS = 4000;
  /** Paused for a while, or between two songs, it stays: its button plays it again. */
  const STAYS_MS = 30_000;

  // What plays that is not a game's: only for who pinned the player.
  const others = $derived(settings.playerOnHome ? openPlayers().filter(({ id }) => id !== "games") : []);
  const playing = $derived(others.find((player) => player.playing)?.id);
  let last = $state<string | undefined>();
  $effect(() => {
    if (playing) {
      last = playing;
      return;
    }
    const gone = setTimeout(() => (last = undefined), STAYS_MS);
    return () => clearTimeout(gone);
  });
  const ofGames = $derived(media.own ? null : media.now);
  // Off Home, and pinned there itself, the music of a game has the corner as soon as nothing else is heard.
  const waits = $derived(!(home && !settings.gameMusicOnHome) && ofGames ? undefined : last);
  const other = $derived(others.find(({ id }) => id === (playing ?? waits)));
  /** The music of the games is silent for a site: it is not what is played. */
  const silenced = $derived(!!web.now?.playing);
  const pinned = $derived(home && settings[homePin(other?.id ?? "games")]);
  /** The one that stands there, if one does. */
  const there = $derived<Player | null>(!pinned ? null : (other ?? (ofGames && openPlayers().find(({ id }) => id === "games")) ?? null));
  const told = $derived(other && !("song" in other.what) ? other.what : null);
  const now = $derived(other ? ("song" in other.what ? other.what.song : null) : ofGames);
  const source = $derived(other && "song" in other.what ? other.what.source : media.source);
  let tags = $state<Tags | undefined>();
  let open = $state(false);
  const file = $derived(now?.file ?? null);

  // Each new song: its tags read, and (where it can be seen) opened out.
  $effect(() => {
    tags = undefined;
    if (!file) return;
    let current = true;
    tagsOf(file, untrack(() => source) ?? undefined).then((read) => current && (tags = read));
    // Only a song that starts where it can be seen opens it out.
    open = untrack(() => shown);
    const close = setTimeout(() => (open = false), OPEN_MS);
    return () => {
      current = false;
      clearTimeout(close);
    };
  });

  const game = $derived(now?.game ? games.get(now.game) : undefined);
  /** Not before the song's file has said what it is called. */
  const names = $derived.by(() => {
    if (told) return { title: told.title, line: told.line };
    if (!now || (other && !now.title && !tags)) return null;
    return { title: now.title ?? songName(now.file, tags), line: (now.title ? null : tags?.artist) ?? game?.title ?? "" };
  });

  // What Y does now: keeps the music playing on, then pauses and plays it.
  const yDoes = $derived(!now?.pinned ? say.viewMenu.goOn : heard(now) ? say.viewMenu.pause : say.viewMenu.play);
  let hinting = $state(false);
  // Shown for a moment when a song starts and whenever what Y does changes.
  $effect(() => {
    void file;
    void yDoes;
    // Pinned, its signs say so all the while.
    if (!file || other || silenced || pinned || !untrack(() => shown)) {
      hinting = false;
      return;
    }
    hinting = true;
    const hide = setTimeout(() => (hinting = false), HINT_MS);
    return () => clearTimeout(hide);
  });

  /** What stands pinned on Home. */
  export const player = () => there;

  const moment = $derived(there && shownMoment(there));
  // The time beside its line ticks each second while it plays.
  let tick = $state(0);
  $effect(() => {
    if (!moment?.playing) return;
    const timer = setInterval(() => tick++, 1000);
    return () => clearInterval(timer);
  });
  const elapsed = $derived.by(() => {
    void tick;
    return moment ? positionNow(moment) : 0;
  });

  /** A bumper down for this long is held. */
  const HELD_MS = 350;
  const STEP_MS = 110;
  let letGo = () => {};
  onDestroy(() => letGo());
  const signs: Partial<Record<"previous" | "next", Element>> = $state({});
  /** The bumper that takes the song along now. */
  let along = $state<"previous" | "next" | null>(null);

  /** The sign goes a little its own way and comes back. */
  function push(part: "previous" | "next"): void {
    const far = part === "next" ? "0.9vh" : "-0.9vh";
    signs[part]?.animate([{ transform: "none" }, { transform: `translateX(${far}) scale(0.88)`, offset: 0.35 }, { transform: "none" }], { duration: 320, easing: "cubic-bezier(0.2, 0.8, 0.2, 1)" });
  }

  /** A bumper on Home: pressed it is another song, held it goes along this one. */
  export function bumper(part: "previous" | "next"): void {
    letGo();
    if (!there) return;
    const way = part === "next" ? 1 : -1;
    let steps = 0;
    const go = () => {
      if (!there || !seekBy(there, way)) clearInterval(steps);
    };
    const begin = setTimeout(() => {
      steps = window.setInterval(go, STEP_MS);
      along = part;
      cue("move");
      go();
    }, HELD_MS);
    let giveUp = () => {};
    letGo = () => {
      clearTimeout(begin);
      clearInterval(steps);
      along = null;
      giveUp();
    };
    giveUp = onceReleased(part, () => {
      letGo();
      if (steps) return land();
      const run = there?.[part];
      cue(run ? "move" : "bump");
      if (run) push(part);
      run?.();
    });
  }

  // The player comes in softly, settling down from just above; it goes the same way.
  function appear(_node: Element, { going = false } = {}) {
    return {
      duration: going ? duration.element : duration.scene,
      easing: cubicOut,
      css: (t: number, u: number) => `opacity: ${t}; transform: translateY(${u * -1.6}vh)`,
    };
  }

  // The next picture comes in over the last one, as a song's does; the next names once the last have gone.
  const over = (_node: Element) => ({ duration: duration.element, easing: cubicInOut, css: (t: number) => `opacity: ${t}; z-index: 1` });
  const under = (_node: Element) => ({ duration: duration.element, css: () => "z-index: 0" });
  // Pause turns into play: the one shrinks away as the other grows in its place.
  const turned = (_node: Element) => ({ duration: duration.element, easing: cubicOut, css: (t: number) => `opacity: ${t}; transform: scale(${0.5 + t / 2})` });
  const named = (_node: Element) => ({ duration: duration.element, easing: cubicOut, css: (t: number) => `opacity: ${t}` });
</script>

{#snippet way(part: "previous" | "next", path: string, can: boolean)}
  <span class="sign" class:missing={!can} class:held={along === part}>
    <svg bind:this={signs[part]} viewBox="0 0 24 24" aria-label={say.viewMenu[part]}><path d={path} /></svg>
  </span>
{/snippet}

{#if now || told}
  <div class="mini" in:appear out:appear={{ going: true }}>
    <div class="frame" class:shown={pinned || (shown && !other && !silenced)} class:open={open || pinned}>
      <div class="hint" class:hinting aria-hidden={!hinting}>
        <ButtonGlyph button="continue" />
        {#key yDoes}<span class="says">{yDoes}</span>{/key}
      </div>
      <div class="cover" class:wide={told?.wide} class:pinned>
        {#if told}
          {#key told.pictures.join()}
            <div class="picture" in:over out:under>
              <FallbackImage sources={told.pictures} onSeen={told.onSeen}>
                {#snippet fallback()}<span class="mark">{#if other?.site}<SiteIcon site={other.site} plain />{/if}</span>{/snippet}
              </FallbackImage>
            </div>
          {/key}
        {:else if now}
          <SongCover {now} {game} {tags} {source} />
        {/if}
      </div>
      <div class="about" class:pinned>
        {#key `${names?.title}${names?.line}`}
          <div class="names" in:named>
            <span class="title">{names?.title}</span>
            <span class="artist">{names?.line}</span>
          </div>
        {/key}
        {#if there && moment}
          <div class="signs" transition:fade={{ duration: duration.element, easing: cubicOut }}>
            {@render way("previous", PREVIOUS, !!there.previous)}
            {#if !other && !now?.pinned}
              <span class="goes-on">{say.viewMenu.goOn}</span>
            {:else}
              <span class="sign">
                {#key there.playing}
                  <svg in:turned out:turned viewBox="0 0 24 24" aria-label={there.playing ? say.viewMenu.pause : say.viewMenu.play}><path d={there.playing ? PAUSE : PLAY} /></svg>
                {/key}
              </span>
            {/if}
            {@render way("next", NEXT, !!there.next)}
          </div>
        {/if}
        {#if moment?.duration}
          <div class="along" transition:fade={{ duration: duration.element, easing: cubicOut }}>
            <span>{clock(elapsed)}</span>
            <div class="line"><Progress now={moment} /></div>
            <span>{clock(moment.duration)}</span>
          </div>
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .mini {
    position: fixed;
    top: 4.5vh;
    left: var(--edge);
    pointer-events: none;
  }

  .frame {
    position: relative;
    display: flex;
    align-items: flex-start;
    gap: 2.4vh;
    opacity: 0;
    transform: translateY(-1vh);
    transition:
      opacity var(--motion-scene) var(--ease-scene),
      transform var(--motion-scene) var(--ease-scene);
  }

  .frame.shown {
    opacity: 1;
    transform: none;
  }

  /* In the middle of the room left of the cover, level with its middle. */
  .hint {
    position: absolute;
    top: 50%;
    left: calc(var(--edge) / -2);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.6vh;
    font-size: 2.4vh;
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
    opacity: 0;
    transform: translate(-50%, -50%);
    transition: opacity var(--motion-scene) var(--ease-out);
  }

  /* It only fades in and out, where it stands. */
  .hint.hinting {
    opacity: 1;
  }

  .says {
    font-size: 1.35vh;
    font-weight: 600;
    white-space: nowrap;
  }

  .cover {
    position: relative;
    --size: 12vh;
    flex: none;
    width: var(--size);
    height: var(--size);
    transition:
      width var(--motion-scene) var(--ease-scene),
      height var(--motion-scene) var(--ease-scene);
  }

  /* Its line and its signs need the room beside it. */
  .cover.pinned {
    --size: 14vh;
  }

  /* A video's picture, as in the player of the left menu. */
  .cover.wide {
    width: calc(var(--size) * 16 / 9);
  }

  .picture {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    overflow: hidden;
    background: #0a0d18;
  }

  .mark {
    width: 5vh;
    height: 5vh;
    font-size: 4vh;
  }

  .names {
    display: flex;
    flex-direction: column;
    gap: 0.4vh;
  }

  .about {
    position: relative;
    min-width: 40vh;
    max-width: 50vh;
    padding-top: 1vh;
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
    opacity: 0;
    transform: translateX(-1vh);
    transition:
      opacity var(--motion-element) var(--ease-out),
      transform var(--motion-element) var(--ease-out);
  }

  /* Its line ends with the cover. */
  .about.pinned {
    width: 44vh;
    margin-top: -0.4vh;
    padding-top: 0;
    line-height: 1.2;
  }

  .open .about {
    opacity: 1;
    transform: none;
  }

  /* Between the names and the line. */
  .signs {
    position: absolute;
    top: 6.8vh;
    left: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 4vh;
    width: 40vh;
    height: 4vh;
  }

  .sign {
    display: grid;
    width: 3.6vh;
    height: 3.6vh;
    transition:
      opacity var(--motion-element) var(--ease-out),
      transform var(--motion-element) var(--ease-out);
  }

  .sign > svg {
    grid-area: 1 / 1;
    width: 100%;
    height: 100%;
    fill: var(--text);
    filter: drop-shadow(0 0.2vh 0.6vh rgb(0 0 0 / 0.5));
  }

  .sign.missing {
    opacity: 0.35;
  }

  /* As long as it takes the song along. */
  .sign.held {
    transform: scale(1.25);
  }

  .goes-on {
    font-size: 2vh;
    font-weight: 600;
  }

  /* At the foot of the cover. */
  .along {
    position: absolute;
    top: 12.4vh;
    left: 0;
    display: flex;
    align-items: center;
    width: 40vh;
    gap: 1.2vh;
    font-size: 1.8vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    --dot: 0.9vh;
    --line: 0.3vh;
  }

  .line {
    flex: 1;
  }

  .title,
  .artist {
    /* Room for the shadow: cut at the letters, it ends in a hard box. */
    overflow: clip;
    overflow-clip-margin: 3vh;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .title {
    font-size: 2.6vh;
    font-weight: 600;
  }

  .artist {
    font-size: 2vh;
    font-weight: 500;
    opacity: 0.75;
  }
</style>
