<script lang="ts">
  import { cue } from "../audio";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { clock } from "../media.svelte";
  import { takeSpots } from "../pointer.svelte";
  import Backdrop from "./Backdrop.svelte";
  import { begun, filmLine, nameOf, type Film } from "./library.svelte";
  import Name from "./Name.svelte";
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
  const buttons = $derived(going ? [say.media.continueFrom(clock(going.position)), say.media.startOver] : [watched?.seen ? say.media.playAgain : say.media.play]);
  let at = $state(0);
  $effect.pre(() => {
    if (at >= buttons.length) at = 0;
  });

  $effect(() => {
    if (covered) return;
    const stops = [onAction(handle), takeSpots({ root: () => row, here: () => `${at}`, choose: (spot) => (at = Number(spot)) })];
    return () => stops.reverse().forEach((stop) => stop());
  });
  let row: HTMLElement;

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

<Backdrop images={film.background} behind="page" />
<div class="page">
  <div class="poster"><Picture images={film.poster} title={nameOf(film)} /></div>
  <div class="words">
    <Name of={film} />
    <p class="line">
      {filmLine(film)}
      {#if film.about?.rating}<span class="rating">IMDb {film.about.rating}</span>{/if}
      {#if watched?.seen}<span class="rating">{say.media.seen}</span>{/if}
    </p>
    {#if film.about?.description}<p class="description">{film.about.description}</p>{/if}
    {#if film.about?.cast.length}<p class="cast">{say.media.with(film.about.cast.slice(0, 4).join(", "))}</p>{/if}
    <div class="buttons" bind:this={row}>
      {#each buttons as label, i (i)}
        <span class="button" data-spot={i} class:focused={i === at}>{label}</span>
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

  p {
    margin: 2vh 0 0;
    font-size: 2.3vh;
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
    font-size: 2vh;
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
    padding: 1.8vh 3.6vh;
    font-size: 2.4vh;
    font-weight: 700;
    background: rgb(255 255 255 / 0.12);
    transition: transform var(--motion-element) var(--ease-out);
  }

  /* The chosen one lights up a little and gets the frame; never a white slab. */
  .button::after {
    content: "";
    position: absolute;
    inset: 0;
    background: rgb(255 255 255 / 0.12);
    outline: 0.35vh solid var(--accent);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .button.focused {
    transform: scale(1.05);
  }

  .button.focused::after {
    opacity: 1;
  }
</style>
