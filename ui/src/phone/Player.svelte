<script lang="ts">
  import { say } from "../lib/lang";
  import { clock } from "../lib/media.svelte";
  import type { Picture as Shown, Playing, Track } from "../lib/phoneTalk";
  import Icon from "./Icon.svelte";
  import { ask, tvNow } from "./line.svelte";
  import Picture from "./Picture.svelte";
  import Slide from "./Slide.svelte";

  // What plays: a film, a song, a video of a page. `film`: the film's own picture.
  let { playing, film }: { playing: Playing; film: Shown } = $props();

  const [BACK_S, ON_S] = [10, 30];

  let tick = $state(0);
  $effect(() => {
    if (!playing.playing) return;
    const timer = setInterval(() => tick++, 500);
    return () => clearInterval(timer);
  });
  /** Dragged there, or asked to go there: until the television is. */
  let target = $state<number | null>(null);
  $effect(() => {
    void playing;
    target = null;
  });
  const position = $derived.by(() => {
    void tick;
    if (target !== null) return target;
    const now = playing.position + (playing.playing ? (tvNow() - playing.at) / 1000 : 0);
    return Math.min(Math.max(now, 0), playing.duration ?? Infinity);
  });

  function go(to: number) {
    target = Math.min(Math.max(to, 0), playing.duration ?? Infinity);
    ask({ ask: "seek", to: target });
  }

  /** A film goes by seconds, songs go one to the next. */
  const songs = $derived(!playing.wide || !playing.seeks);

  let choosing = $state<"subtitles" | "audio" | null>(null);
  const tracks = $derived(choosing ? playing[choosing] : undefined);
  const NONE: Track = { id: -1, name: say.settings.none };
  const nameOf = (kind: "subtitles" | "audio") => {
    const { chosen, all } = playing[kind]!;
    return all.find(({ id }) => id === chosen)?.name ?? NONE.name;
  };

  function choose(id: number) {
    ask({ ask: choosing!, id });
    choosing = null;
  }
</script>

{#if choosing && tracks}
  <div class="list">
    <h2>{choosing === "subtitles" ? say.film.subtitles : say.film.language}</h2>
    {#each [...(choosing === "subtitles" ? [NONE] : []), ...tracks.all.filter(({ id }) => id !== -1)] as { id, name } (id)}
      <button class="row" onclick={() => choose(id)}><span>{name}</span><span class="is">{#if id === tracks.chosen}<Icon name="chosen" />{/if}</span></button>
    {/each}
    <button class="key" onclick={() => (choosing = null)}>{say.common.back}</button>
  </div>
{:else}
  <div class="art" class:wide={playing.wide}><Picture src={film ?? playing.picture} /></div>
  <div class="what">
    <h1>{playing.title}</h1>
    <p>{playing.line || playing.name}</p>
  </div>

  {#if playing.duration}
    <div class="along">
      {#if playing.seeks}
        <div class="bar"><Slide value={position / playing.duration} label={say.film.seek} knob onDrag={(value) => (target = value * playing.duration!)} onDone={(value) => go(value * playing.duration!)} /></div>
      {:else}
        <div class="only"><div style:transform="scaleX({position / playing.duration})"></div></div>
      {/if}
      <p><span>{clock(position)}</span><span>{clock(playing.duration)}</span></p>
    </div>
  {/if}

  <div class="buttons">
    {#if songs}
      <button aria-label={say.viewMenu.previous} disabled={!playing.previous} onclick={() => ask({ ask: "previous" })}><Icon name="previous" /></button>
    {:else}
      <button aria-label={say.phone.lower} onclick={() => go(position - BACK_S)}>−{BACK_S}</button>
    {/if}
    <button class="play" aria-label={playing.playing ? say.film.pause : say.film.play} onclick={() => ask({ ask: "toggle" })}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d={playing.playing ? "M7 4.500h3.200v15H7zM13.800 4.500H17v15h-3.200z" : "M7.500 4.500l12 7.500-12 7.500z"} /></svg>
    </button>
    {#if songs}
      <button aria-label={say.viewMenu.next} disabled={!playing.next} onclick={() => ask({ ask: "next" })}><Icon name="next" /></button>
    {:else}
      <button aria-label={say.phone.higher} onclick={() => go(position + ON_S)}>+{ON_S}</button>
    {/if}
  </div>

  <div class="rows">
    {#if playing.skips}<button class="row" onclick={() => ask({ ask: "skip" })}><Icon name="skip" /><span>{say.film.skipIntro}</span></button>{/if}
    {#if playing.subtitles && playing.subtitles.all.length > 0}
      <button class="row" onclick={() => (choosing = "subtitles")}><Icon name="subtitles" /><span>{say.film.subtitles}</span><span class="is">{nameOf("subtitles")}</span></button>
    {/if}
    {#if playing.audio && playing.audio.all.length > 1}
      <button class="row" onclick={() => (choosing = "audio")}><Icon name="audio" /><span>{say.film.language}</span><span class="is">{nameOf("audio")}</span></button>
    {/if}
    {#if !songs && playing.next}<button class="row" onclick={() => ask({ ask: "next" })}><Icon name="next" /><span>{playing.audio ? say.film.nextEpisode : say.film.next}</span></button>{/if}
  </div>
{/if}

<style>
  .art {
    position: relative;
    flex: 1 1 0;
    min-height: 0;
    max-height: 100vw;
  }

  /* A cover is whole. */
  .art :global(img) {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
  }

  .wide {
    margin: 0 calc(-1 * var(--edge));
    max-height: 70vw;
    margin-bottom: -2.5rem;
  }

  .wide :global(img) {
    object-fit: cover;
    mask-image: linear-gradient(#000 55%, transparent);
    -webkit-mask-image: linear-gradient(#000 55%, transparent);
  }

  .what {
    position: relative;
    flex: none;
  }

  h1 {
    display: -webkit-box;
    overflow: hidden;
    font-size: 1.6rem;
    font-weight: 700;
    line-height: 1.2;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }

  .what p {
    margin-top: 0.3rem;
    color: var(--dim);
    font-weight: 500;
  }

  .along {
    flex: none;
  }

  .bar {
    display: flex;
  }

  .only {
    height: 0.28rem;
    margin: 1.1rem 0;
    background: rgb(255 255 255 / 0.25);
  }

  .only div {
    height: 100%;
    background: #fff;
    transform-origin: left;
  }

  .along p {
    display: flex;
    justify-content: space-between;
    font-size: 0.95rem;
    font-variant-numeric: tabular-nums;
  }

  .buttons {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    gap: 2rem;
  }

  .buttons button {
    display: grid;
    place-items: center;
    width: 4rem;
    height: 4rem;
    border-radius: 50%;
    box-shadow: inset 0 0 0 1px var(--line);
    font-size: 1.05rem;
    font-weight: 700;
  }

  .buttons button:active {
    background: rgb(255 255 255 / 0.2);
  }

  .buttons button:disabled {
    opacity: 0.35;
  }

  .buttons .play {
    width: 5.4rem;
    height: 5.4rem;
    background: #fff;
    color: #08090b;
  }

  .buttons .play:active {
    background: rgb(255 255 255 / 0.75);
  }

  .play svg {
    width: 2.2rem;
    height: 2.2rem;
    fill: currentColor;
    stroke: none;
  }

  .rows,
  .list {
    display: flex;
    flex: none;
    flex-direction: column;
    gap: 0.6rem;
  }

  .list {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }

  .list .key {
    flex: none;
    margin-top: 0.6rem;
  }

  h2 {
    margin-bottom: 0.4rem;
    font-size: 1.35rem;
  }

  .is :global(svg) {
    vertical-align: middle;
  }
</style>
