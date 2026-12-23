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
  // one number or word large. The larger the card, the larger all of it.
  // Until the feed is open only its art looks in from under the row.
  let { item, size, open, focused }: { item: FeedItem; size: "large" | "wide" | "small"; open: boolean; focused: boolean } = $props();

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

<div class="card {size}" class:open class:focused>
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
        {#if shots > 0}
          <!-- The picture as a print, its day written under it. -->
          <div class="print">
            <FallbackImage sources={imageSources([card.screenshots[0].thumbnail, card.screenshots[0].image])} />
            <span>{dayOf(new Date(`${card.date}T12:00`))}</span>
          </div>
        {:else if card.kind === "memory"}
          <div class="icon"><FallbackImage sources={imageSources(card.achievements[0]?.icon ? [card.achievements[0].icon] : [])} /></div>
        {/if}
        <div>
          <b>{#if before}<em class="before">{before}</em>{/if}{n}<em>{after}</em></b>
          <p>
            {#if shots > 0}
              {say.counted.screenshots(shots)}
            {:else if card.kind === "memory"}
              {say.feed.andMore(card.achievements[0]?.name ?? "", card.achievements.length - 1)} · {dayOf(new Date(`${card.date}T12:00`))}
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
          <p>{say.feed.mostly(game.title)}</p>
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

  /* What everything in it is measured in. */
  .small {
    --u: 0.82vh;
  }

  .wide {
    --u: 0.95vh;
  }

  .large {
    --u: 1.45vh;
  }

  /* Chosen as a tile is (Tile.svelte): a little larger, with the white line along its edge. */
  .focused {
    z-index: 1;
    transform: scale(1.04);
  }

  .card::after {
    content: "";
    position: absolute;
    inset: 0;
    outline: 0.35vh solid var(--accent);
    opacity: 0;
    /* Always a layer of its own: drawn with the card, it left thin white lines behind as it went. */
    will-change: opacity;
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
    /* Never too small to read from a sofa. */
    font-size: max(1.6vh, calc(1.6 * var(--u)));
    font-weight: 600;
  }

  .logo {
    position: relative;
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
    gap: calc(1.8 * var(--u));
    font-variant-numeric: tabular-nums;
  }

  .news > div:last-child {
    flex: 1;
    min-width: 0;
  }

  b {
    display: block;
    font-size: calc(4.6 * var(--u));
    font-weight: 300;
    line-height: 1;
    white-space: nowrap;
  }

  /* A title, not a number. */
  .words {
    overflow: hidden;
    font-size: calc(2.5 * var(--u));
    font-weight: 600;
    line-height: 1.25;
    text-overflow: ellipsis;
  }

  em,
  s {
    margin-left: calc(0.8 * var(--u));
    font-size: calc(2.2 * var(--u));
    font-style: normal;
    font-weight: 500;
  }

  em.before {
    margin: 0 calc(0.8 * var(--u)) 0 0;
  }

  s {
    color: rgb(244 244 245 / 0.6);
  }

  p {
    overflow: hidden;
    margin: calc(0.9 * var(--u)) 0 0;
    font-size: max(1.65vh, calc(1.6 * var(--u)));
    font-weight: 500;
    line-height: 1.3;
    color: rgb(244 244 245 / 0.75);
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

  .wide .lines {
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }

  .large .lines {
    -webkit-line-clamp: 3;
    line-clamp: 3;
  }

  .long {
    font-size: calc(3.4 * var(--u));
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
    font-size: calc(3 * var(--u));
    font-weight: 700;
    color: #08090b;
    background: var(--accent);
  }

  .ball {
    flex: none;
    width: calc(13 * var(--u));
    height: calc(13 * var(--u));
    margin: calc(-2 * var(--u)) calc(-1 * var(--u)) calc(-1.6 * var(--u)) calc(-1.6 * var(--u));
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

  .print {
    flex: none;
    width: calc(17 * var(--u));
    padding: calc(0.7 * var(--u)) calc(0.7 * var(--u)) 0;
    color: #1a1c20;
    background: #f1efea;
    box-shadow: 0 calc(0.8 * var(--u)) calc(2.4 * var(--u)) rgb(0 0 0 / 0.5);
    transform: rotate(-2.5deg);
  }

  .print :global(img) {
    aspect-ratio: 16 / 10;
    height: auto;
  }

  .print span {
    display: block;
    padding: calc(0.6 * var(--u)) 0 calc(0.7 * var(--u));
    font-size: calc(1.3 * var(--u));
    font-weight: 600;
    text-align: center;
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
    width: calc(1.5 * var(--u));
    background: var(--accent);
  }

  .bars.year i {
    width: calc(0.9 * var(--u));
  }

  .bars .none {
    opacity: 0.3;
  }
</style>
