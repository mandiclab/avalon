<script lang="ts">
  import { untrack } from "svelte";
  import { cubicInOut, cubicOut } from "svelte/easing";
  import SiteIcon from "../browser/SiteIcon.svelte";
  import { say } from "../lang";
  import { heard, media, songName, tagsOf, type Tags } from "../media.svelte";
  import { duration } from "../motion";
  import { homePin, openPlayers } from "../players.svelte";
  import { settings } from "../settings.svelte";
  import type { Game } from "../types";
  import ButtonGlyph from "./ButtonGlyph.svelte";
  import FallbackImage from "./FallbackImage.svelte";
  import SongCover from "./SongCover.svelte";

  // Top left, while a game's music (or an addon's) plays: the song's cover. The
  // user's own songs are only in the left menu. A new song opens it out for a
  // few seconds with its title and artist; then it is just the cover again. Left of it, Y tells for a moment what it does
  // (Continue, then Pause / Play) when a song starts and when it is pressed.
  //
  // Pinned to Home it stands there with its names beside it all the while, and
  // goes when that stops: for the user's songs and a site out of sight, and
  // apart from those for the music of the games.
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
  /** Paused for a moment, or between two songs, it stays. */
  const STAYS_MS = 4000;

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
  const other = $derived(others.find(({ id }) => id === (playing ?? (heard(ofGames) ? undefined : last))));
  const pinned = $derived(home && settings[homePin(other?.id ?? "games")]);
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
    if (!file || other || !untrack(() => shown)) {
      hinting = false;
      return;
    }
    hinting = true;
    const hide = setTimeout(() => (hinting = false), HINT_MS);
    return () => clearTimeout(hide);
  });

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
  const named = (_node: Element) => ({ duration: duration.element, easing: cubicOut, css: (t: number) => `opacity: ${t}` });
</script>

{#if now || told}
  <div class="mini" in:appear out:appear={{ going: true }}>
    <div class="frame" class:shown={pinned || (shown && !other)} class:open={open || pinned}>
      <div class="hint" class:hinting aria-hidden={!hinting}>
        <ButtonGlyph button="continue" />
        {#key yDoes}<span class="does">{yDoes}</span>{/key}
      </div>
      <div class="cover" class:wide={told?.wide}>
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
      <div class="about">
        {#key `${names?.title}${names?.line}`}
          <div class="names" in:named>
            <span class="title">{names?.title}</span>
            <span class="artist">{names?.line}</span>
          </div>
        {/key}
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

  .does {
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
    max-width: 50vh;
    padding-top: 1vh;
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
    opacity: 0;
    transform: translateX(-1vh);
    transition:
      opacity var(--motion-element) var(--ease-out),
      transform var(--motion-element) var(--ease-out);
  }

  .open .about {
    opacity: 1;
    transform: none;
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
