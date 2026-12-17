<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { imageSources } from "../api";
  import { cue } from "../audio";
  import { dayOf, lasting } from "../format";
  import { onAction, type Action } from "../input";
  import { duration } from "../motion";
  import type { FeedCard, Game, GameId } from "../types";
  import FallbackImage from "./FallbackImage.svelte";
  import Hints from "./Hints.svelte";

  // The week (or the year) that was, over frosted glass: the time played on
  // each of its days, and the games it went to. B closes.
  interface Props {
    recap: Extract<FeedCard, { kind: "recap" }>;
    games: Map<GameId, Game>;
    onClose: () => void;
  }

  let { recap, games, onClose }: Props = $props();

  /** Games named; the rest of them are only counted. */
  const NAMED = 5;
  const DAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
  const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

  const total = $derived(recap.bars.reduce((all, minutes) => all + minutes, 0));
  const most = $derived(Math.max(...recap.bars, 1));
  const named = $derived(recap.games.filter(({ game }) => games.has(game)).slice(0, NAMED));
  const others = $derived(recap.games.length - named.length);
  const span = $derived.by(() => {
    if (recap.year) return recap.date.slice(0, 4);
    const first = new Date(`${recap.date}T12:00`);
    const last = new Date(first);
    last.setDate(first.getDate() + 6);
    return `${dayOf(first).replace(/ \d{4}$/, "")} to ${dayOf(last)}`;
  });
  /** Over a bar: hours alone are enough there. */
  const brief = (minutes: number) => (minutes === 0 ? "" : minutes < 60 ? `${minutes} min` : `${Number((minutes / 60).toFixed(minutes < 600 ? 1 : 0))} h`);

  // Subscribed last, so the page underneath gets nothing while this is open.
  $effect(() =>
    onAction((action: Action) => {
      if (action === "back") onClose();
      else cue("bump");
    }),
  );

  function rise(_node: Element) {
    return {
      duration: duration.element,
      easing: cubicOut,
      css: (t: number, u: number) => `opacity: ${t}; transform: translateY(${u * 2}vh)`,
    };
  }
</script>

<div class="recap" transition:rise>
  <header>
    <h1>{lasting(total * 60)}</h1>
    <p>{span}</p>
  </header>
  <div class="sides">
    <div class="bars" class:year={recap.year}>
      {#each recap.bars as minutes, i (i)}
        <div class="bar">
          <div class="rise">
            <span>{brief(minutes)}</span>
            <i class:none={minutes === 0} style:--share={minutes / most}></i>
          </div>
          <em>{(recap.year ? MONTHS : DAYS)[i]}</em>
        </div>
      {/each}
    </div>
    <ol>
      {#each named as { game, minutes } (game)}
        <li>
          <div class="cover"><FallbackImage sources={imageSources(games.get(game)?.artwork.cover ?? [])} /></div>
          <span>{games.get(game)?.title}</span>
          <b>{lasting(minutes * 60)}</b>
        </li>
      {/each}
      {#if others > 0}
        <li class="others">and {others} more</li>
      {/if}
    </ol>
  </div>
  <div class="hints"><Hints hints={[{ button: "back", label: "Back" }]} /></div>
</div>

<style>
  .recap {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    gap: 5vh;
    padding: 17vh var(--edge) 13vh;
    font-variant-numeric: tabular-nums;
  }

  h1 {
    margin: 0;
    font-size: 7vh;
    font-weight: 300;
    line-height: 1;
  }

  p {
    margin: 1.4vh 0 0;
    font-size: 2vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.65);
  }

  .sides {
    flex: 1;
    min-height: 0;
    display: flex;
    gap: 9vh;
  }

  .bars {
    flex: 1;
    display: flex;
    gap: 2.4vh;
  }

  .bars.year {
    gap: 1.2vh;
  }

  .bar {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1.1vh;
    min-width: 0;
    font-size: 1.8vh;
    font-weight: 500;
    white-space: nowrap;
  }

  .rise {
    flex: 1;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    align-items: center;
    gap: 0.9vh;
    width: 100%;
  }

  .bar i {
    width: 100%;
    /* The longest leaves room for its hours above it. */
    height: calc((100% - 3.4vh) * var(--share));
    min-height: 0.35vh;
    background: var(--accent);
  }

  .bar .none {
    opacity: 0.25;
  }

  .bar em {
    font-style: normal;
    color: rgb(244 244 245 / 0.65);
  }

  ol {
    flex: none;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    gap: 1.6vh;
    width: 62vh;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: 2vh;
    font-size: 2.1vh;
    font-weight: 500;
  }

  li span {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  li b {
    font-weight: 600;
  }

  .cover {
    flex: none;
    width: 4.8vh;
    height: 7.2vh;
    background: rgb(255 255 255 / 0.06);
  }

  .others {
    color: rgb(244 244 245 / 0.65);
  }

  .hints {
    position: absolute;
    right: var(--edge);
    bottom: 5vh;
  }
</style>
