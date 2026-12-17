<script lang="ts">
  import { cue } from "../audio";
  import { onAction, type Action } from "../input";
  import { clock } from "../media.svelte";
  import Backdrop from "./Backdrop.svelte";
  import { begun, filmLine, nameOf, type Film } from "./library.svelte";
  import Picture from "./Picture.svelte";

  // A film: what it is about, and Play.
  interface Props {
    film: Film;
    covered: boolean;
    onPlay: (anew: boolean) => void;
    onOptions: () => void;
    onBack: () => void;
  }

  let { film, covered, onPlay, onOptions, onBack }: Props = $props();

  const watched = $derived(film.watched);
  const going = $derived(begun(watched));
  const buttons = $derived(going ? [`Continue from ${clock(going.position)}`, "Start over"] : [watched?.seen ? "Play again" : "Play"]);
  let at = $state(0);
  $effect.pre(() => {
    if (at >= buttons.length) at = 0;
  });

  $effect(() => {
    if (!covered) return onAction(handle);
  });

  function handle(action: Action) {
    switch (action) {
      case "left":
      case "right": {
        const next = at + (action === "left" ? -1 : 1);
        if (next < 0 || next >= buttons.length) return cue("bump");
        at = next;
        return;
      }
      case "confirm":
        return onPlay(at === 1);
      case "options":
        return onOptions();
      case "back":
        return onBack();
      default:
        cue("bump");
    }
  }
</script>

<Backdrop images={film.background} />
<div class="page">
  <div class="poster"><Picture images={film.poster} title={nameOf(film)} /></div>
  <div class="words">
    <h2>{nameOf(film)}</h2>
    <p class="line">
      {filmLine(film)}
      {#if film.about?.rating}<span class="rating">IMDb {film.about.rating}</span>{/if}
      {#if watched?.seen}<span class="rating">Seen</span>{/if}
    </p>
    {#if film.about?.description}<p class="description">{film.about.description}</p>{/if}
    {#if film.about?.cast.length}<p class="cast">With {film.about.cast.slice(0, 4).join(", ")}</p>{/if}
    <div class="buttons">
      {#each buttons as label, i (i)}
        <span class="button" class:focused={i === at}>{label}</span>
      {/each}
    </div>
  </div>
</div>

<style>
  .page {
    position: fixed;
    right: var(--edge);
    bottom: 11vh;
    left: var(--edge);
    display: flex;
    align-items: flex-end;
    gap: 5vh;
  }

  .poster {
    flex: none;
    width: 36vh;
    height: 54vh;
    box-shadow: 0 2vh 6vh rgb(0 0 0 / 0.5);
  }

  .words {
    max-width: 92vh;
  }

  h2 {
    margin: 0;
    font-size: 5.6vh;
    font-weight: 600;
    line-height: 1.1;
  }

  p {
    margin: 2vh 0 0;
    font-size: 2.1vh;
    font-weight: 500;
    line-height: 1.5;
  }

  .line,
  .cast {
    color: rgb(244 244 245 / 0.75);
  }

  .rating {
    margin-left: 1.2vh;
    padding: 0.3vh 1vh;
    outline: 0.15vh solid rgb(255 255 255 / 0.5);
    font-size: 1.7vh;
    font-weight: 700;
    color: var(--text);
  }

  .description {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 5;
    line-clamp: 5;
  }

  .buttons {
    display: flex;
    gap: 2vh;
    margin-top: 4vh;
  }

  .button {
    position: relative;
    padding: 1.6vh 3.4vh;
    font-size: 2.2vh;
    font-weight: 700;
    background: rgb(255 255 255 / 0.12);
    transition:
      transform var(--motion-element) var(--ease-out),
      background-color var(--motion-micro) var(--ease-out),
      color var(--motion-micro) var(--ease-out);
  }

  .button.focused {
    transform: scale(1.06);
    background: var(--accent);
    color: #000;
  }
</style>
