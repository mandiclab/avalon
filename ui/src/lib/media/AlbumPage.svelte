<script lang="ts">
  import { cue } from "../audio";
  import { onAction, type Action } from "../input";
  import { listSpots, takeSpots } from "../pointer.svelte";
  import { say } from "../lang";
  import { clock, heard, media } from "../media.svelte";
  import { lasting } from "../format";
  import type { Album } from "./library.svelte";
  import Picture from "./Picture.svelte";
  import Rows from "./Rows.svelte";
  import { playSongs, shuffle, songOn } from "./songs.svelte";

  // An album, or all the songs: its cover on the left, its songs on the right.
  interface Props {
    album: Album;
    /** A menu is open over it. */
    covered: boolean;
    onOptions: (song: number) => void;
    onBack: () => void;
  }

  let { album, covered, onOptions, onBack }: Props = $props();

  const on = $derived(songOn());
  // svelte-ignore state_referenced_locally
  let at = $state(Math.max(album.songs.findIndex((song) => song.path === songOn()), 0));
  const total = $derived(album.songs.reduce((sum, song) => sum + (song.duration ?? 0), 0));
  /** Who sings is said only where it is not the same for all. */
  const mixed = $derived(new Set(album.songs.map((song) => song.artist)).size > 1);

  $effect(() => {
    if (covered) return;
    const stops = [onAction(handle), takeSpots(listSpots(() => list, (row) => (at = row)))];
    return () => stops.reverse().forEach((stop) => stop());
  });
  let list = $state<Rows>();

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = at + (action === "up" ? -1 : 1);
        if (next < 0 || next >= album.songs.length) return cue("bump");
        at = next;
        return;
      }
      case "confirm":
        cue("toggleOn");
        return playSongs(album.songs, at);
      case "pause":
        cue("toggleOn");
        return shuffle(album.songs);
      case "options":
        return onOptions(at);
      case "back":
        return onBack();
      default:
        cue("bump");
    }
  }
</script>

<div class="page">
  <aside>
    <div class="cover"><Picture file={album.cover} whole title={album.title} /></div>
    <h2>{album.title}</h2>
    <p>{album.artist}</p>
    <p class="dim">{[album.year, say.counted.music(album.songs.length), lasting(total)].filter(Boolean).join(" · ")}</p>
  </aside>
  <div class="songs">
    <Rows bind:this={list} count={album.songs.length} {at} rowVh={6.8} seen={11}>
      {#snippet row(i)}
        {@const song = album.songs[i]}
        <div class="song" class:focused={i === at}>
          <span class="number">
            {#if song.path === on}
              <svg viewBox="0 0 24 24" aria-label={say.media.playing}><path d={heard(media.now) ? "M8 5l11 7-11 7z" : "M7 5h3.5v14H7zM13.5 5H17v14h-3.5z"} /></svg>
            {:else}{i + 1}{/if}
          </span>
          <span class="name">
            <span class="title">{song.title}</span>
            {#if mixed && song.artist}<span class="artist">{song.artist}</span>{/if}
          </span>
          <span class="time">{song.duration ? clock(song.duration) : ""}</span>
        </div>
      {/snippet}
    </Rows>
  </div>
</div>

<style>
  .page {
    position: fixed;
    inset: 16vh var(--edge) 0;
    display: flex;
    gap: 7vh;
  }

  aside {
    flex: none;
    width: 42vh;
  }

  .cover {
    height: 42vh;
    margin-bottom: 3vh;
    box-shadow: 0 2vh 6vh rgb(0 0 0 / 0.45);
  }

  h2 {
    margin: 0;
    font-size: 3.6vh;
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  p {
    margin: 1vh 0 0;
    font-size: 2.1vh;
    font-weight: 500;
  }

  .dim {
    color: var(--text-dim);
  }

  .songs {
    flex: 1;
    min-width: 0;
  }

  .song {
    position: relative;
    display: flex;
    align-items: center;
    gap: 2.2vh;
    height: 6vh;
    padding: 0 2.4vh;
    background: rgb(255 255 255 / 0.05);
    font-size: 2.2vh;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .song::after {
    content: "";
    position: absolute;
    inset: 0;
    outline: 0.35vh solid var(--accent);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .song.focused {
    transform: scale(1.015);
  }

  .song.focused::after {
    opacity: 1;
  }

  .number {
    flex: none;
    display: grid;
    place-items: center;
    width: 4vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    color: var(--text-dim);
  }

  .number svg {
    width: 2.4vh;
    height: 2.4vh;
    fill: var(--text);
  }

  .name {
    display: flex;
    flex: 1;
    align-items: baseline;
    gap: 1.6vh;
    min-width: 0;
  }

  .title,
  .artist {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .title {
    font-weight: 600;
  }

  .artist {
    flex: 1;
    min-width: 20%;
    font-size: 2vh;
    color: var(--text-dim);
  }

  .time {
    flex: none;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    color: var(--text-dim);
  }
</style>
