<script lang="ts">
  import { imageSources } from "../api";
  import { described } from "../achievements";
  import { ending, labelOf, type FeedItem } from "../feed.svelte";
  import { ago, dayOf, lasting } from "../format";
  import { backdropSources } from "../images";
  import { DIAMOND } from "../shapes";
  import FallbackImage from "./FallbackImage.svelte";
  import Sphere from "./Sphere.svelte";
  import TrimmedImage from "./TrimmedImage.svelte";

  // One card of the feed: its game's art behind, what kind of news it is in
  // the upper left corner and the game's logo in the other (the two that show
  // while the feed only peeks out), and the news itself along the foot, its
  // one number or word large.
  let { item, focused }: { item: FeedItem; focused: boolean } = $props();

  const card = $derived(item.card);
  const game = $derived(item.game);
  const art = $derived(
    card.kind === "memory" && card.screenshots.length > 0
      ? imageSources([card.screenshots[0].image, card.screenshots[0].thumbnail])
      : backdropSources(game),
  );

  const RING = 17;
  const AROUND = 2 * Math.PI * RING;
  const share = (a: number, b: number) => (b > 0 ? a / b : 0);
  /** The first line that says something: not a heading, not a list's mark. */
  const summary = (text: string) =>
    text
      .split("\n")
      .map((line) => line.replace(/^[\s•*–-]+/, ""))
      .find((line) => line.length > 20 && !/^\[.*\]$/.test(line.trim())) ?? "";
  const sum = (bars: number[]) => bars.reduce((all, minutes) => all + minutes, 0);
</script>

<div class="card" class:focused>
  <div class="inside">
    <FallbackImage sources={art} />
    <div class="shade"></div>
    <header>
      <span>{labelOf(card)}</span>
      <div class="logo">
        <TrimmedImage sources={imageSources(game.artwork.logo)} alt={game.title} stands="top-right" lit>
          {#snippet fallback()}<span class="name">{game.title}</span>{/snippet}
        </TrimmedImage>
      </div>
    </header>

    <div class="news">
      {#if card.kind === "sale" && card.wished.price}
        {@const price = card.wished.price}
        <div class="off">−{price.percent}%</div>
        <div>
          <b>{price.now}<s>{price.before}</s></b>
          <p>{price.ends ? ending(price.ends) : "On sale now"}</p>
        </div>
      {:else if card.kind === "release"}
        {@const price = card.wished.price}
        <div>
          <b>{card.wished.released && ago(card.wished.released) !== "today" ? "Out now" : "Out today"}</b>
          <p>{price ? (price.percent > 0 ? `${price.now}, ${price.percent}% off at launch` : price.now) : "In Steam's store"}</p>
        </div>
      {:else if card.kind === "milestone"}
        <div class="ball"><Sphere {game} /></div>
        <div>
          {#if card.hours === null}
            <b class="with-icon"><svg viewBox="0 0 24 24" aria-hidden="true"><path d={DIAMOND} /></svg>100%</b>
            <p>All {game.achievements?.total ?? ""} achievements · {ago(card.at)}</p>
          {:else}
            <b>{card.hours.toLocaleString("en-US")}<em>h</em></b>
            <p>Reached {ago(card.at)}</p>
          {/if}
        </div>
      {:else if card.kind === "memory"}
        {@const shots = card.screenshots.length}
        {#if shots > 0}
          <!-- The picture as a print, its day written under it. -->
          <div class="print">
            <FallbackImage sources={imageSources([card.screenshots[0].thumbnail, card.screenshots[0].image])} />
            <span>{dayOf(new Date(`${card.date}T12:00`))}</span>
          </div>
        {:else}
          <div class="icon"><FallbackImage sources={imageSources(card.achievements[0]?.icon ? [card.achievements[0].icon] : [])} /></div>
        {/if}
        <div>
          <b>{card.years}<em>{card.years === 1 ? "year ago" : "years ago"}</em></b>
          <p>
            {#if shots > 0}
              {shots} {shots === 1 ? "screenshot" : "screenshots"}
            {:else}
              {card.achievements[0]?.name}{card.achievements.length > 1 ? ` and ${card.achievements.length - 1} more` : ""} · {dayOf(new Date(`${card.date}T12:00`))}
            {/if}
          </p>
        </div>
      {:else if card.kind === "almost"}
        <svg class="ring" viewBox="0 0 40 40" aria-hidden="true">
          <circle class="whole" cx="20" cy="20" r={RING} />
          <circle cx="20" cy="20" r={RING} stroke-dasharray="{AROUND * share(card.unlocked, card.total)} {AROUND}" transform="rotate(-90 20 20)" />
        </svg>
        <div>
          <b>{card.unlocked}<em>/ {card.total}</em></b>
          <p>Next: {described(card.left[0]).name}{card.left[0].rarity !== null ? ` · ${Math.round(card.left[0].rarity)}% have it` : ""}</p>
        </div>
      {:else if card.kind === "update"}
        <div>
          <b class="words">{card.notes.title}</b>
          <p>{summary(card.notes.text)}</p>
        </div>
      {:else if card.kind === "recap"}
        {@const most = Math.max(...card.bars)}
        <div class="bars" class:year={card.year}>
          {#each card.bars as minutes, i (i)}<i style:height="{4 + 96 * share(minutes, most)}%" class:none={minutes === 0}></i>{/each}
        </div>
        <div>
          <b>{lasting(sum(card.bars) * 60)}</b>
          <p>Mostly {game.title}</p>
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .card {
    position: relative;
    flex: none;
    height: var(--card-height);
    aspect-ratio: 16 / 9;
    background: rgb(20 22 26);
    transform-origin: center bottom;
    will-change: transform;
    transition: transform var(--motion-element) var(--ease-out);
  }

  /* Chosen as a tile is (Tile.svelte): a little larger, with the white line along its edge. */
  .focused {
    z-index: 1;
    transform: scale(1.05);
  }

  .card::after {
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

  .inside,
  .shade {
    position: absolute;
    inset: 0;
  }

  .inside {
    overflow: hidden;
  }

  .shade {
    background:
      linear-gradient(to bottom, rgb(0 0 0 / 0.72), rgb(0 0 0 / 0.3) 30%, transparent 50%),
      linear-gradient(to top, rgb(0 0 0 / 0.88), rgb(0 0 0 / 0.5) 40%, transparent 75%);
  }

  header {
    position: absolute;
    top: 2vh;
    left: 2.2vh;
    right: 2.2vh;
    display: flex;
    justify-content: space-between;
    font-size: 1.8vh;
    font-weight: 600;
  }

  .logo {
    position: relative;
    width: 17vh;
    height: 5.2vh;
    text-align: right;
  }

  .name {
    font-weight: 700;
  }

  .news {
    position: absolute;
    left: 2.2vh;
    right: 2.2vh;
    bottom: 2vh;
    display: flex;
    align-items: flex-end;
    gap: 1.8vh;
    font-variant-numeric: tabular-nums;
  }

  .news > div:last-child {
    flex: 1;
    min-width: 0;
  }

  b {
    display: block;
    font-size: 4.6vh;
    font-weight: 300;
    line-height: 1;
    white-space: nowrap;
  }

  /* A title, not a number. */
  .words {
    overflow: hidden;
    font-size: 2.5vh;
    font-weight: 600;
    line-height: 1.25;
    text-overflow: ellipsis;
  }

  em,
  s {
    margin-left: 0.8vh;
    font-size: 2.2vh;
    font-style: normal;
    font-weight: 500;
  }

  s {
    color: rgb(244 244 245 / 0.6);
  }

  p {
    overflow: hidden;
    margin: 0.9vh 0 0;
    font-size: 1.75vh;
    font-weight: 500;
    line-height: 1.3;
    color: rgb(244 244 245 / 0.75);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .off {
    flex: none;
    align-self: stretch;
    display: grid;
    place-items: center;
    padding: 0 1.4vh;
    font-size: 3vh;
    font-weight: 700;
    color: #08090b;
    background: var(--accent);
  }

  .ball {
    flex: none;
    width: 13vh;
    height: 13vh;
    margin: -2vh -1vh -1.6vh -1.6vh;
  }

  .with-icon {
    display: flex;
    align-items: center;
    gap: 1vh;
  }

  .with-icon svg {
    width: 3.4vh;
    height: 3.4vh;
    fill: var(--text);
  }

  .print {
    flex: none;
    width: 17vh;
    padding: 0.7vh 0.7vh 0;
    color: #1a1c20;
    background: #f1efea;
    box-shadow: 0 0.8vh 2.4vh rgb(0 0 0 / 0.5);
    transform: rotate(-2.5deg);
  }

  .print :global(img) {
    aspect-ratio: 16 / 10;
    height: auto;
  }

  .print span {
    display: block;
    padding: 0.6vh 0 0.7vh;
    font-size: 1.3vh;
    font-weight: 600;
    text-align: center;
  }

  .icon {
    flex: none;
    width: 8vh;
    height: 8vh;
  }

  .ring {
    flex: none;
    width: 8vh;
    height: 8vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 2.4;
  }

  .whole {
    opacity: 0.22;
  }

  .bars {
    flex: none;
    display: flex;
    align-items: flex-end;
    gap: 0.6vh;
    height: 8vh;
  }

  .bars i {
    width: 1.5vh;
    background: var(--accent);
  }

  .bars.year i {
    width: 0.9vh;
  }

  .bars .none {
    opacity: 0.3;
  }
</style>
