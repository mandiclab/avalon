<script lang="ts">
  import { untrack } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { say } from "../lang";
  import { heard, media, songName, tagsOf, type Tags } from "../media.svelte";
  import { duration } from "../motion";
  import type { Game } from "../types";
  import ButtonGlyph from "./ButtonGlyph.svelte";
  import SongCover from "./SongCover.svelte";

  // Top left, while a game's music (or an addon's) plays: the song's cover. The
  // user's own songs are only in the left menu. A new song opens it out for a
  // few seconds with its title and artist; then it is just the cover again. Left of it, Y tells for a moment what it does
  // (Continue, then Pause / Play) when a song starts and when it is pressed.
  interface Props {
    games: Map<string, Game>;
    /** The screen has room for it (Home, a game's page). */
    shown: boolean;
  }

  let { games, shown }: Props = $props();

  const OPEN_MS = 4000;
  const HINT_MS = 4000;

  const now = $derived(media.own ? null : media.now);
  let tags = $state<Tags | undefined>();
  let open = $state(false);
  const file = $derived(now?.file ?? null);

  // Each new song: its tags read, and (where it can be seen) opened out.
  $effect(() => {
    tags = undefined;
    if (!file) return;
    let current = true;
    tagsOf(file).then((read) => current && (tags = read));
    // Only a song that starts where it can be seen opens it out.
    open = untrack(() => shown);
    const close = setTimeout(() => (open = false), OPEN_MS);
    return () => {
      current = false;
      clearTimeout(close);
    };
  });

  const game = $derived(now?.game ? games.get(now.game) : undefined);

  // What Y does now: keeps the music playing on, then pauses and plays it.
  const yDoes = $derived(!now?.pinned ? say.viewMenu.goOn : heard(now) ? say.viewMenu.pause : say.viewMenu.play);
  let hinting = $state(false);
  // Shown for a moment when a song starts and whenever what Y does changes.
  $effect(() => {
    void file;
    void yDoes;
    if (!file || !untrack(() => shown)) return;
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
</script>

{#if now}
  <div class="mini" in:appear out:appear={{ going: true }}>
    <div class="frame" class:shown class:open class:paused={!heard(now)}>
      <div class="hint" class:hinting aria-hidden={!hinting}>
        <ButtonGlyph button="continue" />
        {#key yDoes}<span class="does">{yDoes}</span>{/key}
      </div>
      <div class="cover">
        <SongCover {now} {game} {tags} />
      </div>
      <div class="about">
        <span class="title">{now.title ?? songName(now.file, tags)}</span>
        <span class="artist">{(now.title ? null : tags?.artist) ?? game?.title ?? ""}</span>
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
  }

  .about {
    display: flex;
    flex-direction: column;
    gap: 0.4vh;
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
