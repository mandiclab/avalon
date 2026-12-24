<script lang="ts">
  import { say } from "../lang";
  import { clock, songName, tagsOf, type Source, type Tags } from "../media.svelte";
  import type { Listed } from "../players.svelte";
  import { cliffOf } from "./cliffs.svelte";
  import Quality from "./Quality.svelte";
  import { gradeOf } from "./quality";

  // A song in a list: its number (or that it is on), name, who sings it, how
  // good it sounds and how long it is.
  interface Props {
    song: Listed;
    number: number;
    source: Source;
    /** It is on now: heard, or paused. */
    on: "heard" | "paused" | null;
    focused: boolean;
  }

  let { song, number, source, on, focused }: Props = $props();

  // What the list does not know the song's own tags say.
  let tags = $state<Tags | undefined>();
  $effect(() => {
    tags = undefined;
    if (song.title && song.duration) return;
    let current = true;
    tagsOf(song.file, source).then((read) => current && (tags = read));
    return () => (current = false);
  });
  const format = $derived(song.format ?? tags?.format);
  const length = $derived(song.duration ?? tags?.duration);
  const artist = $derived(song.artist ?? (song.title ? null : tags?.artist));
</script>

<div class="song" class:on class:focused>
  <span class="number">
    {#if on}
      <svg viewBox="0 0 24 24" aria-label={on === "heard" ? say.media.playing : say.media.paused}><path d={on === "heard" ? "M7 4l13 8-13 8z" : "M6.5 4.5h4v15h-4zM13.5 4.5h4v15h-4z"} /></svg>
    {:else}{number}{/if}
  </span>
  <span class="title">{song.title ?? songName(song.file, tags)}</span>
  <span class="artist">{artist ?? ""}</span>
  {#if format}<span class="quality"><Quality grade={gradeOf(format, cliffOf(song.file))} /></span>{/if}
  <span class="length">{length ? clock(length) : ""}</span>
</div>

<style>
  .song {
    position: relative;
    display: flex;
    align-items: center;
    gap: 2vh;
    height: 6.4vh;
    padding: 0 2.2vh;
    background: rgb(255 255 255 / 0.055);
    font-size: 2.2vh;
  }

  .song::after {
    content: "";
    position: absolute;
    inset: 0;
    outline: 0.35vh solid var(--accent);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .focused::after {
    opacity: 1;
  }

  .number {
    flex: none;
    display: grid;
    place-items: center;
    width: 3vh;
    font-size: 2vh;
    font-weight: 600;
  }

  .number,
  .artist,
  .length,
  .quality {
    font-variant-numeric: tabular-nums;
    color: rgb(244 244 245 / 0.58);
  }

  svg {
    width: 2vh;
    height: 2vh;
    fill: currentColor;
  }

  .title,
  .artist {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .title {
    flex: 0 1 auto;
    font-weight: 600;
  }

  .artist {
    flex: 1 1 20%;
    font-size: 1.95vh;
    font-weight: 500;
  }

  .quality {
    font-size: 1.9vh;
    line-height: 1;
  }

  .length {
    flex: none;
    min-width: 4.6vh;
    font-size: 2vh;
    font-weight: 500;
    text-align: right;
  }

  .on .number,
  .on .length {
    color: var(--text);
  }
</style>
