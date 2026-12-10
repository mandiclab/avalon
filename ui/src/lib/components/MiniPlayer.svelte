<script lang="ts">
  import { untrack } from "svelte";
  import { media, songName, tagsOf, type Tags } from "../media.svelte";
  import type { Game } from "../types";
  import Progress from "./Progress.svelte";
  import SongArt from "./SongArt.svelte";

  // Top left, while music plays: the song's picture, small, and under it how
  // far it has played. A new song opens it out for a few seconds with its
  // title and artist; then it is just the picture again.
  interface Props {
    games: Map<string, Game>;
    /** The screen has room for it (Home, a game's page). */
    shown: boolean;
  }

  let { games, shown }: Props = $props();

  const OPEN_MS = 4000;

  const now = $derived(media.now);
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
</script>

{#if now}
  <div class="mini" class:shown class:open class:paused={!now.playing}>
    <div class="cover">
      <div class="square">
        <SongArt file={now.file} {tags} {game} />
        {#if !now.playing}
          <svg class="pause" viewBox="0 0 24 24" aria-label="Paused"><path d="M8 6h3v12H8zM13 6h3v12h-3z" /></svg>
        {/if}
      </div>
      {#if now.pinned}
        <!-- Picked in the player: it plays on whatever is chosen. -->
        <svg class="pin" viewBox="0 0 24 24" aria-label="Pinned"><path d="M9 3h6l-1 6 3 3v2h-4v7l-1 1-1-1v-7H7v-2l3-3z" /></svg>
      {/if}
      <div class="line"><Progress {now} /></div>
    </div>
    <div class="about">
      <span class="title">{songName(now.file, tags)}</span>
      <span class="artist">{tags?.artist ?? game?.title ?? ""}</span>
    </div>
  </div>
{/if}

<style>
  .mini {
    position: fixed;
    top: 4.5vh;
    left: var(--edge);
    display: flex;
    align-items: flex-start;
    gap: 1.6vh;
    pointer-events: none;
    opacity: 0;
    transform: translateY(-1vh);
    transition:
      opacity var(--motion-scene) var(--ease-scene),
      transform var(--motion-scene) var(--ease-scene);
  }

  .mini.shown {
    opacity: 1;
    transform: none;
  }

  .cover {
    position: relative;
    width: 5.6vh;
  }

  .square {
    position: relative;
    height: 5.6vh;
    /* A hairline edge, like the player's own picture on the right. */
    outline: 0.12vh solid rgb(255 255 255 / 0.28);
    outline-offset: -0.12vh;
    box-shadow: 0 0.4vh 1.6vh rgb(0 0 0 / 0.45);
  }

  .square > :global(.art) {
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .paused .square > :global(.art) {
    opacity: 0.45;
  }

  .pause {
    position: absolute;
    inset: 25%;
    fill: var(--text);
  }

  .pin {
    position: absolute;
    top: -0.8vh;
    right: -0.8vh;
    width: 1.9vh;
    height: 1.9vh;
    padding: 0.25vh;
    border-radius: 50%;
    background: var(--accent);
    fill: #000;
  }

  .line {
    margin-top: 0.9vh;
    --dot: 0.8vh;
    --line: 0.25vh;
  }

  .about {
    display: flex;
    flex-direction: column;
    gap: 0.3vh;
    max-width: 44vh;
    padding-top: 0.5vh;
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
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .title {
    font-size: 2.2vh;
    font-weight: 600;
  }

  .artist {
    font-size: 1.7vh;
    font-weight: 500;
    opacity: 0.75;
  }
</style>
