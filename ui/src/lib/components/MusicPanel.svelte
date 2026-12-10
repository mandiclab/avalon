<script lang="ts">
  import { untrack } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import { onAction, type Action } from "../input";
  import { clock, command, media, positionNow, songName, tagsOf, type Album, type Tags } from "../media.svelte";
  import { duration } from "../motion";
  import { stage } from "../stage.svelte";
  import type { Game } from "../types";
  import Hints, { type Hint } from "./Hints.svelte";
  import Progress from "./Progress.svelte";
  import SongArt from "./SongArt.svelte";

  // The music player (View, M): a panel from the left. On top what is playing,
  // how far it is (the line with its dot) and its times; under it every game
  // with music, and A opens a game's songs. A plays a song (and pins it: it
  // plays on whatever game is chosen), X pauses, the bumpers skip.
  interface Props {
    games: Map<string, Game>;
    onClose: () => void;
  }

  let { games, onClose }: Props = $props();

  /** Each row's height (vh): the list scrolls a row at a time. */
  const ROW_VH = 7.4;
  /** Rows kept above the chosen one while scrolling. */
  const LEAD = 2;

  const title = (album: Album) => games.get(album.game)?.title ?? "";
  const albums = $derived(
    media.albums.filter((album) => games.has(album.game)).sort((a, b) => title(a).localeCompare(title(b))),
  );

  // Opens on the game playing (or the one chosen), at the list of games.
  let level = $state<"games" | "songs">("games");
  let gameIndex = $state(
    untrack(() => Math.max(0, albums.findIndex((album) => album.game === (media.now?.game ?? stage.game?.id)))),
  );
  let songIndex = $state(0);
  const album = $derived(albums[gameIndex] as Album | undefined);

  // The open game's songs' tags, as they are read.
  let tags = $state<Record<string, Tags>>({});
  $effect(() => {
    if (level !== "songs" || !album) return;
    let current = true;
    for (const file of album.files) {
      if (!(file in tags)) tagsOf(file).then((read) => current && (tags[file] = read));
    }
    return () => (current = false);
  });

  const now = $derived(media.now);
  const nowTags = $state<{ file: string | null; tags: Tags | undefined }>({ file: null, tags: undefined });
  $effect(() => {
    const file = now?.file ?? null;
    if (file === nowTags.file) return;
    nowTags.file = file;
    nowTags.tags = undefined;
    if (file) tagsOf(file).then((read) => nowTags.file === file && (nowTags.tags = read));
  });
  const nowGame = $derived(now?.game ? games.get(now.game) : undefined);

  let innerHeight = $state(window.innerHeight);
  let listHeight = $state(0);
  const count = $derived(level === "games" ? albums.length : (album?.files.length ?? 0));
  const index = $derived(level === "games" ? gameIndex : songIndex);
  const row = $derived((ROW_VH * innerHeight) / 100);
  const offset = $derived.by(() => {
    const visible = Math.max(1, Math.floor(listHeight / row));
    const lead = Math.min(LEAD, Math.floor((visible - 1) / 2));
    return Math.max(0, Math.min(index - lead, count - visible)) * row;
  });
  // More rows below the last one in sight.
  const more = $derived(count * row - offset > listHeight + 1);

  $effect(() => onAction(handle));

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = Math.min(Math.max(index + (action === "up" ? -1 : 1), 0), count - 1);
        if (next === index || count === 0) return cue("bump");
        if (level === "games") gameIndex = next;
        else songIndex = next;
        break;
      }
      case "right":
      case "confirm":
        if (level === "games") {
          if (!album) return cue("bump");
          cue("enter");
          const playing = now && now.game === album.game ? album.files.indexOf(now.file) : -1;
          songIndex = Math.max(0, playing);
          level = "songs";
        } else if (action === "confirm" && album) {
          command({ action: "play", game: album.game, file: album.files[songIndex] });
        } else cue("bump");
        break;
      case "left":
      case "back":
        if (level === "songs") {
          cue("leave");
          level = "games";
        } else if (action === "back") {
          cue("menuClose");
          onClose();
        } else cue("bump");
        break;
      case "pause":
        if (!now) return cue("bump");
        cue(now.playing ? "toggleOff" : "toggleOn");
        command({ action: now.playing ? "pause" : "resume" });
        break;
      case "previous":
      case "next":
        if (!now) return cue("bump");
        cue("move");
        command({ action });
        break;
      default:
        cue("bump");
    }
  }

  const hints = $derived<Hint[]>([
    { button: "confirm", label: level === "games" ? "Open" : "Play" },
    ...(now
      ? ([
          { button: "pause", label: now.playing ? "Pause" : "Resume" },
          { button: "bumpers", label: "Previous / Next" },
        ] satisfies Hint[])
      : []),
    { button: "back", label: level === "games" ? "Close" : "Back" },
  ]);

  // The panel comes in from the left edge and goes back the same way.
  function slide(_node: Element) {
    return {
      duration: duration.scene,
      easing: cubicOut,
      css: (t: number) => `transform: translateX(${(t - 1) * 100}%)`,
    };
  }

  // Times under the line: how far, and how long (ticking each second while it plays).
  let tick = $state(0);
  $effect(() => {
    if (!now?.playing) return;
    const timer = setInterval(() => tick++, 1000);
    return () => clearInterval(timer);
  });
  const elapsed = $derived.by(() => {
    void tick;
    return now ? positionNow(now) : 0;
  });
</script>

<svelte:window bind:innerHeight />

<div class="veil" transition:fade={{ duration: duration.element, easing: cubicOut }}></div>
<div class="panel" role="dialog" aria-label="Music" transition:slide>
  <header>
    <h2>Music</h2>
    {#if media.source}<span class="from">from {media.source.name}</span>{/if}
  </header>

  <section class="now">
    {#if now}
      <div class="big-art">
        <SongArt file={now.file} tags={nowTags.tags} game={nowGame} />
      </div>
      <div class="about">
        <span class="song">
          {songName(now.file, nowTags.tags)}
          {#if now.pinned}
            <svg class="pin" viewBox="0 0 24 24" aria-label="Pinned"><path d="M9 3h6l-1 6 3 3v2h-4v7l-1 1-1-1v-7H7v-2l3-3z" /></svg>
          {/if}
        </span>
        <span class="artist">{nowTags.tags?.artist ?? nowGame?.title ?? ""}</span>
        {#if nowTags.tags?.album}<span class="album">{nowTags.tags.album}</span>{/if}
      </div>
      <div class="timeline">
        <Progress {now} />
        <div class="times">
          <span>{clock(elapsed)}</span>
          {#if now.duration}<span>{clock(now.duration)}</span>{/if}
        </div>
      </div>
    {:else}
      <p class="quiet">Nothing playing. Choose a game's music below.</p>
    {/if}
  </section>

  <div class="heading">
    {#if level === "songs" && album}
      <svg class="back" viewBox="0 0 24 24" aria-hidden="true"><path d="M15 5l-7 7 7 7" /></svg>
      {title(album)}
    {:else}
      Games
    {/if}
  </div>

  <div class="list" class:more bind:clientHeight={listHeight}>
    {#key level === "songs" ? album?.game : "games"}
      <ul style:transform="translateY({-offset}px)" in:fade={{ duration: duration.element, easing: cubicOut }}>
        {#if level === "games"}
          {#each albums as each, i (each.game)}
            {@const game = games.get(each.game)}
            <li class:focused={i === gameIndex}>
              <div class="thumb"><SongArt file="" tags={undefined} {game} /></div>
              <div class="words">
                <span class="name">{game?.title}</span>
                <span class="detail">{each.files.length} {each.files.length === 1 ? "song" : "songs"}</span>
              </div>
              {#if now?.game === each.game}
                <svg class="playing" viewBox="0 0 24 24" aria-label="Playing"><path d="M5 9h3v6H5zM10.5 5h3v14h-3zM16 8h3v8h-3z" /></svg>
              {/if}
            </li>
          {/each}
        {:else if album}
          {#each album.files as file, i (file)}
            <li class:focused={i === songIndex}>
              <div class="thumb"><SongArt {file} tags={tags[file]} game={games.get(album.game)} /></div>
              <div class="words">
                <span class="name">{songName(file, tags[file])}</span>
                <span class="detail">
                  {[tags[file]?.artist, tags[file]?.duration ? clock(tags[file].duration ?? 0) : null].filter(Boolean).join(" · ")}
                </span>
              </div>
              {#if now?.file === file}
                <svg class="playing" viewBox="0 0 24 24" aria-label="Playing"><path d="M5 9h3v6H5zM10.5 5h3v14h-3zM16 8h3v8h-3z" /></svg>
              {/if}
            </li>
          {/each}
        {/if}
      </ul>
    {/key}
  </div>

  <footer><Hints {hints} /></footer>
</div>

<style>
  .veil {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 0.5);
  }

  .panel {
    position: fixed;
    top: 0;
    bottom: 0;
    left: 0;
    display: flex;
    flex-direction: column;
    width: max(36vw, 62vh);
    padding: 6vh 4.5vh 4.5vh var(--edge);
    background: linear-gradient(to right, rgb(5 7 14 / 0.97), rgb(5 7 14 / 0.9));
    box-shadow: 1vh 0 6vh rgb(0 0 0 / 0.5);
    will-change: transform;
  }

  header {
    display: flex;
    align-items: baseline;
    gap: 1.4vh;
  }

  h2 {
    margin: 0;
    font-size: 3.2vh;
    font-weight: 700;
  }

  .from {
    font-size: 1.7vh;
    font-weight: 500;
    opacity: 0.6;
  }

  .now {
    display: grid;
    grid-template-columns: 15vh 1fr;
    grid-template-rows: auto auto;
    column-gap: 2.4vh;
    row-gap: 2.4vh;
    margin-top: 4vh;
  }

  .big-art {
    width: 15vh;
    height: 15vh;
    box-shadow: 0 0.6vh 2.4vh rgb(0 0 0 / 0.5);
  }

  .about {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 0.6vh;
    min-width: 0;
  }

  .song {
    display: flex;
    align-items: center;
    gap: 1vh;
    font-size: 2.8vh;
    font-weight: 700;
    line-height: 1.2;
  }

  .pin {
    flex: none;
    width: 2.2vh;
    height: 2.2vh;
    fill: var(--text);
  }

  .artist {
    font-size: 2vh;
    font-weight: 500;
    opacity: 0.8;
  }

  .album {
    font-size: 1.7vh;
    opacity: 0.55;
  }

  .song,
  .artist,
  .album,
  .name,
  .detail {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .timeline {
    grid-column: 1 / -1;
    --dot: 1.3vh;
    --line: 0.35vh;
  }

  .times {
    display: flex;
    justify-content: space-between;
    margin-top: 0.8vh;
    font-size: 1.6vh;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    opacity: 0.7;
  }

  .quiet {
    grid-column: 1 / -1;
    margin: 0;
    font-size: 2vh;
    opacity: 0.6;
  }

  .heading {
    display: flex;
    align-items: center;
    gap: 0.6vh;
    margin: 4.5vh 0 1.6vh;
    font-size: 1.8vh;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    opacity: 0.6;
  }

  .back {
    width: 2vh;
    height: 2vh;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
  }

  /* The last row in sight fades out at the edge, so the list reads as going on. */
  .list {
    flex: 1;
    min-height: 0;
    overflow: hidden;
  }

  .list.more {
    mask-image: linear-gradient(to bottom, #000 calc(100% - 5vh), transparent);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    transition: transform var(--motion-element) var(--ease-out);
  }

  li {
    display: flex;
    align-items: center;
    gap: 1.8vh;
    height: 7.4vh;
    padding: 0 1.6vh 0 1vh;
    transition:
      background-color var(--motion-micro) var(--ease-out),
      color var(--motion-micro) var(--ease-out);
  }

  /* The chosen row is a white bar, like the options in a menu. */
  li.focused {
    background: var(--accent);
    color: #000;
  }

  .thumb {
    flex: none;
    width: 5.4vh;
    height: 5.4vh;
  }

  .words {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 0.3vh;
    min-width: 0;
  }

  .name {
    font-size: 2.1vh;
    font-weight: 600;
  }

  .detail {
    min-height: 1.6vh;
    font-size: 1.6vh;
    font-weight: 500;
    opacity: 0.65;
  }

  .playing {
    flex: none;
    width: 2.2vh;
    height: 2.2vh;
    fill: currentColor;
  }

  footer {
    margin-top: 3vh;
  }

  footer :global(.hints) {
    flex-wrap: wrap;
    row-gap: 1.2vh;
  }
</style>
