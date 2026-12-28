<script lang="ts">
  import { imageSources } from "../api";
  import { described } from "../achievements";
  import { labelOf, type FeedItem } from "../feed.svelte";
  import { ago, dayOf, daysSince, ending, lasting } from "../format";
  import { backdropSources } from "../images";
  import { say } from "../lang";
  import { begun, episodeName, left } from "../media/library.svelte";
  import { settings } from "../settings.svelte";
  import { TROPHY } from "../shapes";
  import FallbackImage from "./FallbackImage.svelte";
  import Sphere from "./Sphere.svelte";
  import TrimmedImage from "./TrimmedImage.svelte";

  // One card of the feed: its game's art behind, what kind of news it is in
  // the upper left corner and the game's logo in the other (the two that show
  // while the feed only peeks out), and the news itself along the foot, its
  // one number or word large. The larger the card, the larger all of it, but
  // never so large that the art, which is what the card is known by, is covered.
  // Until the feed is open it is a plain tile in the theme's colour, as those
  // over it are; its art comes through as it rises, one card after another.
  let { item, size, order, open, focused }: { item: FeedItem; size: "large" | "wide" | "small"; order: number; open: boolean; focused: boolean } = $props();

  /** The last of them does not keep one waiting. */
  const LAST_TURN = 5;

  const card = $derived(item.card);
  const game = $derived(item.game);
  const art = $derived(
    (card.kind === "memory" || card.kind === "pictures") && card.screenshots.length > 0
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

<div class="card framed {size}" class:open class:focused style:--turn={Math.min(order, LAST_TURN)}>
  <div class="inside">
    {#if card.kind === "wishlist"}
      <!-- The covers of what is wanted most, side by side. -->
      <div class="covers">
        {#each card.top.slice(0, size === "wide" ? 6 : 3) as wished (wished.game)}
          <div><FallbackImage sources={imageSources(wished.artwork.cover)} /></div>
        {/each}
      </div>
    {:else}
      <FallbackImage sources={art} />
    {/if}
    <div class="shade"></div>
    <header>
      <span>{labelOf(card)}</span>
      {#if card.kind !== "wishlist"}
        <div class="logo">
          <TrimmedImage sources={card.kind === "series" ? game.artwork.logo.map(({ value }) => value) : imageSources(game.artwork.logo)} alt={game.title} stands="top-right" lit>
            {#snippet fallback()}<span class="name">{game.title}</span>{/snippet}
          </TrimmedImage>
        </div>
      {/if}
    </header>
    <div class="plain"></div>

    <div class="news">
      {#if card.kind === "sale" && card.wished.price}
        {@const price = card.wished.price}
        <div class="off">−{price.percent}%</div>
        <div>
          <b>{price.now}<s>{price.before}</s></b>
          <p>{price.ends ? ending(price.ends, settings.clock24) : say.feed.onSaleNow}</p>
        </div>
      {:else if card.kind === "release"}
        {@const price = card.wished.price}
        <div>
          <b>{card.wished.released && daysSince(card.wished.released) > 0 ? say.feed.outNow : say.feed.outToday}</b>
          <p>{price ? (price.percent > 0 ? say.feed.atLaunch(price.now, price.percent) : price.now) : say.feed.inStore}</p>
        </div>
      {:else if card.kind === "milestone"}
        <div class="ball"><Sphere {game} /></div>
        <div>
          {#if card.hours === null}
            <b class="with-icon"><svg viewBox="0 0 24 24" aria-hidden="true"><path d={TROPHY} /></svg>100%</b>
            <p>{say.feed.allOf(game.achievements?.total ?? null)}{size === "small" ? "" : ` · ${ago(card.at)}`}</p>
          {:else}
            <b>{say.number(card.hours)}<em>h</em></b>
            <p>{say.feed.reached(ago(card.at))}</p>
          {/if}
        </div>
      {:else if card.kind === "memory" || card.kind === "pictures"}
        {@const shots = card.screenshots.length}
        {@const { before, n, after } = say.time.ago(card.kind === "pictures" ? card.months : card.years * 12)}
        {#if card.kind === "memory" && shots === 0}
          <div class="icon"><FallbackImage sources={imageSources(card.achievements[0]?.icon ? [card.achievements[0].icon] : [])} /></div>
        {/if}
        <div>
          <b>{#if before}<em class="before">{before}</em>{/if}{n}<em>{after}</em></b>
          <p>
            {#if shots > 0}
              {say.counted.screenshots(shots)} · {dayOf(new Date(`${card.date}T12:00`))}
            {:else if card.kind === "memory"}
              {size === "small" ? say.counted.achievements(card.achievements.length) : say.feed.andMore(card.achievements[0]?.name ?? "", card.achievements.length - 1)} · {dayOf(new Date(`${card.date}T12:00`))}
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
          <p>{say.feed.next(described(card.left[0]).name)}{card.left[0].rarity !== null && size !== "small" ? ` · ${say.feed.haveIt(Math.round(card.left[0].rarity))}` : ""}</p>
        </div>
      {:else if card.kind === "update"}
        <div>
          <b class="words">{card.notes.title}</b>
          <p class="lines">{summary(card.notes.text)}</p>
        </div>
      {:else if card.kind === "recap"}
        {@const most = Math.max(...card.bars)}
        <div class="bars" class:year={card.year}>
          {#each card.bars as minutes, i (i)}<i style:height="{4 + 96 * share(minutes, most)}%" class:none={minutes === 0}></i>{/each}
        </div>
        <div>
          <b class="long">{lasting(sum(card.bars) * 60)}</b>
          <p class="lines two">{say.feed.mostly(game.title)}</p>
        </div>
      {:else if card.kind === "series"}
        {@const { series, season, episode, seen } = card}
        {#if seen}
          <div>
            <b class="words">{say.feed.episode(season, episode.number)}<em>{episodeName(episode)}</em></b>
            <div class="episodes">
              {#each seen as one, i (i)}<i class:seen={one}></i>{/each}
            </div>
            <p>{begun(episode.watched) ? left(episode.watched) : say.feed.watched(seen.filter((one) => one).length, seen.length)}</p>
          </div>
        {:else}
          <div>
            <b class="words">{say.counted.seasons(series.seasons.length)} · {say.counted.episodes(series.seasons.reduce((all, { episodes }) => all + episodes.length, 0))}</b>
            {#if series.about?.description}<p class="lines">{series.about.description}</p>{/if}
          </div>
        {/if}
      {:else if card.kind === "wishlist"}
        <div>
          <b>{card.count}<em>{say.feed.game(card.count)}</em></b>
          <p>{say.feed.salesNow(card.sales)}</p>
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .card {
    position: relative;
    height: 100%;
    background: rgb(20 22 26);
    transform-origin: center bottom;
    will-change: transform;
    transition: transform var(--motion-element) var(--ease-out);
  }

  /* What its room and its drawings are measured in; its writing: the smallest
     there is, never too small to read from a sofa (2.45vh are the 26 px of a
     1080p TV that Xbox asks for, Apple 23), and its one number. */
  .small {
    --u: 0.86vh;
    --least: 2.45vh;
    --number: 4.9vh;
  }

  .wide {
    --u: 0.95vh;
    --least: 2.55vh;
    --number: 5.4vh;
  }

  .large {
    --u: 1.45vh;
    --least: 2.9vh;
    --number: 7.2vh;
  }

  /* Chosen as a tile is (Tile.svelte): a little larger, in the light. */
  .focused {
    z-index: 1;
    transform: scale(1.04);
  }

  /* Its light is always a layer of its own: drawn with the card, it left thin lines behind as it went. */
  .card::before,
  .card::after {
    will-change: opacity;
  }

  .inside,
  .shade,
  .plain {
    position: absolute;
    inset: 0;
  }

  /* Darker than the tiles over it: it lies under them, and they come first. */
  .plain {
    background: linear-gradient(rgb(0 0 0 / 0.42) 0 0), var(--tile);
    transition: opacity calc(var(--motion-scene) * 0.65) var(--ease-scene);
  }

  .open .plain {
    opacity: 0;
    transition-duration: var(--motion-scene);
    transition-delay: calc(var(--turn) * 55ms);
  }

  .inside {
    overflow: hidden;
  }

  /* Only behind what is written, as high as that is: between them the art is as it is. */
  .shade {
    background:
      linear-gradient(to bottom, rgb(0 0 0 / 0.6), rgb(0 0 0 / 0.28) calc(2.6 * var(--least)), transparent calc(4.6 * var(--least))),
      linear-gradient(to top, rgb(0 0 0 / 0.88), rgb(0 0 0 / 0.6) calc(1.9 * var(--number)), transparent calc(3.6 * var(--number)));
  }

  /* On bright art too. */
  header,
  .news {
    text-shadow: 0 0.1vh 0.7vh rgb(0 0 0 / 0.75);
  }

  .shade,
  header {
    opacity: 0;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .open .shade,
  .open header {
    opacity: 1;
  }

  header {
    position: absolute;
    top: calc(2 * var(--u));
    left: calc(2.2 * var(--u));
    right: calc(2.2 * var(--u));
    display: flex;
    justify-content: space-between;
    font-size: var(--least);
    font-weight: 600;
  }

  .logo {
    position: relative;
    flex: none;
    width: calc(17 * var(--u));
    height: calc(5.2 * var(--u));
    text-align: right;
  }

  .name {
    font-weight: 700;
  }

  .news {
    position: absolute;
    left: calc(2.2 * var(--u));
    right: calc(2.2 * var(--u));
    bottom: calc(2 * var(--u));
    display: flex;
    align-items: flex-end;
    gap: calc(1.6 * var(--u));
    font-variant-numeric: tabular-nums;
  }

  .news > div:last-child {
    flex: 1;
    min-width: 0;
  }

  b {
    display: block;
    font-size: var(--number);
    font-weight: 450;
    line-height: 1;
    white-space: nowrap;
  }

  /* A title, not a number. */
  .words {
    overflow: hidden;
    font-size: calc(1.12 * var(--least));
    font-weight: 650;
    line-height: 1.25;
    text-overflow: ellipsis;
  }

  em,
  s {
    margin-left: calc(0.8 * var(--u));
    font-size: calc(1.06 * var(--least));
    font-style: normal;
    font-weight: 550;
  }

  em.before {
    margin: 0 calc(0.8 * var(--u)) 0 0;
  }

  s {
    color: rgb(244 244 245 / 0.72);
  }

  p {
    overflow: hidden;
    margin: calc(0.9 * var(--u)) 0 0;
    font-size: var(--least);
    font-weight: 550;
    line-height: 1.25;
    color: rgb(244 244 245 / 0.88);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* An update says more where there is room. */
  .lines {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 1;
    line-clamp: 1;
    white-space: normal;
  }

  .two,
  .wide .lines {
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }

  .large .lines {
    -webkit-line-clamp: 3;
    line-clamp: 3;
  }

  .long {
    font-size: calc(0.85 * var(--number));
  }

  .covers {
    display: flex;
    height: 100%;
  }

  .covers > div {
    position: relative;
    flex: 1;
    min-width: 0;
  }

  .off {
    flex: none;
    align-self: stretch;
    display: grid;
    place-items: center;
    padding: 0 calc(1.4 * var(--u));
    font-size: calc(0.62 * var(--number));
    font-weight: 700;
    color: #08090b;
    text-shadow: none;
    background: var(--accent);
  }

  .ball {
    flex: none;
    width: calc(9 * var(--u));
    height: calc(9 * var(--u));
    margin: 0 calc(-0.7 * var(--u)) calc(-0.9 * var(--u)) calc(-1.1 * var(--u));
  }

  .with-icon {
    display: flex;
    align-items: center;
    gap: calc(1 * var(--u));
  }

  .with-icon svg {
    width: calc(3.4 * var(--u));
    height: calc(3.4 * var(--u));
    fill: var(--text);
  }

  .icon {
    flex: none;
    width: calc(8 * var(--u));
    height: calc(8 * var(--u));
  }

  .ring {
    flex: none;
    width: calc(8 * var(--u));
    height: calc(8 * var(--u));
    fill: none;
    stroke: var(--text);
    stroke-width: 2.4;
  }

  .whole {
    opacity: 0.22;
  }

  /* A season, an episode after another. */
  .episodes {
    display: flex;
    gap: calc(0.4 * var(--u));
    margin-top: calc(1.2 * var(--u));
  }

  .episodes i {
    flex: 1;
    height: calc(0.5 * var(--u));
    background: var(--accent);
    opacity: 0.28;
  }

  .episodes .seen {
    opacity: 1;
  }

  .bars {
    flex: none;
    display: flex;
    align-items: flex-end;
    gap: calc(0.6 * var(--u));
    height: calc(8 * var(--u));
  }

  .bars i {
    width: calc(1.2 * var(--u));
    background: var(--accent);
  }

  .bars.year i {
    width: calc(0.9 * var(--u));
  }

  .bars .none {
    opacity: 0.3;
  }
</style>
