<script lang="ts">
  import { untrack } from "svelte";
  import { cue } from "../audio";
  import { onAction, type Action } from "../input";
  import { listSpots, takeSpots, tappable } from "../pointer.svelte";
  import Backdrop from "./Backdrop.svelte";
  import { episodeName, left, nameOf, progress, seasonName, seriesLine, upNext, type Episode, type Series } from "./library.svelte";
  import Name from "./Name.svelte";
  import Picture from "./Picture.svelte";
  import Rows from "./Rows.svelte";
  import { say } from "../lang";

  // A series: its seasons by the bumpers, the chosen one's episodes in rows. It
  // opens on the episode to see next.
  interface Props {
    series: Series;
    covered: boolean;
    onPlay: (episode: Episode) => void;
    onOptions: (episode: Episode, season: number) => void;
    onBack: () => void;
  }

  let { series, covered, onPlay, onOptions, onBack }: Props = $props();

  let due = untrack(() => upNext(series));
  let season = $state(due.season);
  let at = $state(due.episode);
  // One was seen: the one after it is chosen.
  $effect(() => {
    const now = upNext(series);
    if (now.season === due.season && now.episode === due.episode) return;
    due = now;
    season = now.season;
    at = now.episode;
  });
  const episodes = $derived(series.seasons[Math.min(season, series.seasons.length - 1)].episodes);
  const chosen = $derived(episodes[Math.min(at, episodes.length - 1)]);

  $effect(() => {
    if (covered) return;
    const stops = [onAction(handle), takeSpots(listSpots(() => list, (row) => (at = row)))];
    return () => stops.reverse().forEach((stop) => stop());
  });
  let list = $state<Rows>();

  function toSeason(next: number) {
    if (next === season) return;
    cue("move");
    season = next;
    at = 0;
  }

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = at + (action === "up" ? -1 : 1);
        if (next < 0 || next >= episodes.length) return cue("bump");
        at = next;
        return;
      }
      case "left":
      case "right":
      case "previous":
      case "next": {
        const next = season + (action === "left" || action === "previous" ? -1 : 1);
        if (next < 0 || next >= series.seasons.length) return cue("bump");
        return toSeason(next);
      }
      case "confirm":
        return onPlay(chosen);
      case "options":
        return onOptions(chosen, season);
      case "back":
        return onBack();
      default:
        cue("bump");
    }
  }
</script>

<Backdrop images={series.background} behind="page" />
<div class="page">
  <aside>
    <div class="poster"><Picture images={series.poster} title={nameOf(series)} /></div>
    <Name of={series} small />
    <p class="dim">{seriesLine(series)}</p>
    {#if series.about?.description}<p class="description">{series.about.description}</p>{/if}
  </aside>
  <div class="episodes">
    <div class="seasons">
      {#each series.seasons as { number }, i (number)}
        {#if Math.abs(i - season) < 6}<span class:chosen={i === season} {@attach tappable(() => toSeason(i))}>{seasonName(number)}</span>{/if}
      {/each}
    </div>
    {#key season}
      <Rows bind:this={list} count={episodes.length} {at} rowVh={14} seen={5}>
        {#snippet row(i)}
          {@const episode = episodes[i]}
          {@const watched = progress(episode.watched)}
          <div class="episode" class:focused={i === at}>
            <div class="still">
              <Picture images={episode.picture} file={episode.picture.length ? null : episode.path} title={String(episode.number)} />
              {#if watched !== undefined}
                <div class="progress"><div style:transform="scaleX({watched})"></div></div>
              {/if}
            </div>
            <div class="words">
              <span class="name">{episode.number}. {episodeName(episode)}</span>
              {#if episode.description}<span class="said">{episode.description}</span>{/if}
            </div>
            {#if watched !== undefined}
              <span class="state">{left(episode.watched)}</span>
            {:else if episode.watched?.seen}
              <svg viewBox="0 0 24 24" aria-label={say.media.seen}><path d="M4 12.5l5 5L20 6.5" /></svg>
            {/if}
          </div>
        {/snippet}
      </Rows>
    {/key}
  </div>
</div>

<style>
  .page {
    position: fixed;
    inset: 16vh var(--edge) 0;
    display: flex;
    gap: 6vh;
  }

  aside {
    flex: none;
    width: 40vh;
  }

  .poster {
    width: 28vh;
    height: 42vh;
    margin-bottom: 2.6vh;
    box-shadow: 0 2vh 6vh rgb(0 0 0 / 0.5);
  }

  p {
    margin: 1.4vh 0 0;
    font-size: 2vh;
    font-weight: 500;
    line-height: 1.5;
  }

  .dim {
    color: rgb(244 244 245 / 0.7);
  }

  .description {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 4;
    line-clamp: 4;
  }

  .episodes {
    flex: 1;
    min-width: 0;
  }

  .seasons {
    display: flex;
    gap: 3vh;
    height: 3vh;
    margin-bottom: 3vh;
    overflow: hidden;
    font-size: 2.2vh;
    font-weight: 600;
    line-height: 3vh;
    white-space: nowrap;
    color: var(--text-dim);
  }

  .seasons .chosen {
    color: var(--text);
  }

  .episode {
    position: relative;
    display: flex;
    align-items: center;
    gap: 2.4vh;
    height: 12.6vh;
    padding-right: 2.6vh;
    background: rgb(9 12 24 / 0.72);
    transition: transform var(--motion-element) var(--ease-out);
  }

  .episode::after {
    content: "";
    position: absolute;
    inset: 0;
    outline: 0.35vh solid var(--accent);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .episode.focused {
    transform: scale(1.015);
  }

  .episode.focused::after {
    opacity: 1;
  }

  .still {
    position: relative;
    flex: none;
    width: 22.4vh;
    height: 100%;
  }

  .progress {
    position: absolute;
    right: 0;
    bottom: 0;
    left: 0;
    height: 0.6vh;
    background: rgb(8 9 11 / 0.75);
  }

  .progress div {
    height: 100%;
    background: var(--accent);
    transform-origin: 0 50%;
  }

  .words {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 0.8vh;
    min-width: 0;
  }

  .name {
    overflow: hidden;
    font-size: 2.4vh;
    font-weight: 700;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .said {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    font-size: 1.95vh;
    font-weight: 500;
    line-height: 1.4;
    color: rgb(244 244 245 / 0.75);
  }

  .state {
    flex: none;
    font-size: 2vh;
    font-weight: 600;
  }

  .episode > svg {
    flex: none;
    width: 2.8vh;
    height: 2.8vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 2;
  }
</style>
