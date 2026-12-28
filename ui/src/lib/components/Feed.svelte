<script lang="ts" module>
  /** What of the feed the player is in: none of it (the row has the cursor), its cards, a card
      opened over the art's frosted glass, or pictures over the whole screen. */
  export type FeedLevel = "closed" | "cards" | "glass" | "pictures";
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import { cue } from "../audio";
  import { actionOf, headlineOf, sawCard, type FeedItem } from "../feed.svelte";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import type { SeriesCard } from "../media/feedCard";
  import { duration, textRise } from "../motion";
  import { go, Led, Steps, takeSpots } from "../pointer.svelte";
  import type { Game, GameId } from "../types";
  import { cardAt, COLUMNS, layOut } from "../feedLayout";
  import { finds } from "../../scenes";
  import FeedCard from "./FeedCard.svelte";
  import FrostedArt from "./FrostedArt.svelte";
  import Hints from "./Hints.svelte";
  import PatchNotesReader from "./PatchNotesReader.svelte";
  import RecapReader from "./RecapReader.svelte";
  import ScreenshotViewer from "./ScreenshotViewer.svelte";

  // The feed under the home row. While the Home tile is chosen the tops of its
  // first cards look in at the foot of the screen; down from there brings it up
  // over the row: a grid of cards, the first one large, that slides up as the
  // cursor goes down it. Up from its first row, or B, goes back to the Home
  // tile. A opens a card right here, or goes where its news is.
  interface Props {
    items: FeedItem[];
    /** Every game, for a week that was played in several. */
    games: Map<GameId, Game>;
    /** Their tops show under the row: the cursor is on the Home tile or the cubes. */
    peeking: boolean;
    /** A game's page is open over it. */
    paged: boolean;
    level?: FeedLevel;
    /** The chosen card. */
    at?: number;
    /** To a wished game's page in Steam's store. */
    onStore: (id: GameId) => void;
    /** To the game's own page. */
    onGame: (game: Game) => void;
    /** To the achievements left in it. */
    onLeft: (game: Game) => void;
    /** To the game in the theme's scene. */
    onFind: (game: Game) => void;
    /** To the whole wishlist. */
    onWishlist: () => void;
    /** Its next episode plays, or its page opens. */
    onSeries: (card: SeriesCard) => void;
  }

  let {
    items,
    games,
    peeking,
    paged,
    level = $bindable("closed"),
    at = $bindable(0),
    onStore,
    onGame,
    onLeft,
    onFind,
    onWishlist,
    onSeries,
  }: Props = $props();

  const open = $derived(level !== "closed");
  const item = $derived(items[at] ?? null);
  const card = $derived(item?.card ?? null);
  /** The other updates, for going from one's notes to the next. */
  const updates = $derived(items.flatMap(({ card }, i) => (card.kind === "update" ? [i] : [])));
  let picture = $state(0);

  const spots = $derived(layOut(items.length));
  const spot = $derived(spots[at]);
  /** The place of the grid the cursor came to: from a card two rows high it goes on in the row it was in. */
  let place = $state({ column: 0, row: 0 });
  const here = $derived(spot && cardAt(spots, place.column, place.row) === at ? place : { column: spot?.column ?? 0, row: spot?.row ?? 0 });
  /** Rows slid up out of the way: the row before the chosen card's stays in sight. Two fingers take them as far as they like. */
  const mostSlid = $derived(Math.max(...spots.map(({ row, rows }) => row + rows), 2) - 2);
  const led = new Led(() => (spot ? Math.max(0, Math.min(spot.row + spot.rows - 2, mostSlid)) : 0), () => mostSlid);
  const slid = $derived(open ? led.now : 0);
  $effect(() => {
    if (!open) led.free();
  });

  // Rows fade out under the heading. A mask over the whole grid is a good part of
  // what the feed costs the graphics card, so it is there only while they slide.
  // At rest that strip is the gap between two rows, but for a card two rows high
  // that is cut there: that one fades on its own (`cut`).
  let sliding = $state(false);
  $effect(() => {
    void slid;
    sliding = true;
    const arrived = setTimeout(() => (sliding = false), duration.scene);
    return () => clearTimeout(arrived);
  });

  // Seen once the cursor has rested on it: passing by is not reading.
  const READ_MS = 700;
  $effect(() => {
    if (!open || !card) return;
    const read = card;
    const seen = setTimeout(() => sawCard(read), READ_MS);
    return () => clearTimeout(seen);
  });

  // Only while it is open: then it, not the row, has the buttons.
  $effect(() => {
    if (!open) return;
    return untrack(() => {
      const stops = [
        onAction(handle),
        takeSpots({
          root: () => feed,
          here: () => `feed ${at}`,
          choose: (spot) => {
            at = Number(spot.slice(5));
            place = { column: spots[at].column, row: spots[at].row };
          },
          scroll: (_, y) => {
            out.by(y, led.now < 0.02);
            led.by(y / ((innerHeight * ROW_VH) / 100));
          },
          led,
        }),
      ];
      return () => stops.reverse().forEach((stop) => stop());
    });
  });
  let feed: HTMLElement;
  /** A row and the gap after it. */
  const ROW_VH = 30;
  /** Up from the top, it closes. */
  const out = new Steps((by) => by < 0 && go("back"), true);

  function handle(action: Action) {
    switch (action) {
      case "left":
      case "right":
      case "up":
      case "down": {
        if (!spot) return;
        const { column, row } = here;
        if (action === "up" && spot.row === 0) return void (level = "closed");
        const to = {
          left: { column: spot.column - 1, row },
          right: { column: spot.column + spot.columns, row },
          up: { column, row: spot.row - 1 },
          down: { column, row: spot.row + spot.rows },
        }[action];
        const next = cardAt(spots, to.column, to.row);
        if (next === -1) return cue("bump");
        place = to;
        at = next;
        break;
      }
      case "back":
        level = "closed";
        break;
      case "confirm":
        if (item) enter(item);
        break;
      default:
        cue("bump");
    }
  }

  function enter({ card, game }: FeedItem) {
    switch (card.kind) {
      case "sale":
      case "release":
        return onStore(card.wished.game);
      case "wishlist":
        return onWishlist();
      case "series":
        return onSeries(card);
      case "milestone":
        return finds ? onFind(game) : onGame(game);
      case "almost":
        return onLeft(game);
      case "pictures":
      case "memory":
        if (card.screenshots.length === 0) return onGame(game);
        picture = 0;
        level = "pictures";
        break;
      case "update":
      case "recap":
        level = "glass";
        break;
    }
    cue("enter");
  }

  function stepUpdate(by: 1 | -1): boolean {
    const next = updates[updates.indexOf(at) + by];
    if (next === undefined) return false;
    at = next;
    return true;
  }

  function leaveCard() {
    cue("leave");
    level = "cards";
  }
</script>

{#if item && (card?.kind === "update" || card?.kind === "recap")}
  <FrostedArt game={item.game} shown={level === "glass"} />
{/if}

<section class="feed" bind:this={feed} class:open class:peeking class:paged class:behind={level === "glass"} aria-hidden={!open}>
  <div class="shade"></div>
  <div class="heading">
    {#key card?.key}
      <h1 in:textRise>{item ? headlineOf(item) : ""}</h1>
    {/key}
    {#if card}
      <Hints
        hints={[
          { button: "confirm", label: actionOf(card) },
          { button: "back", label: say.common.back },
        ]}
      />
    {/if}
  </div>
  <div class="window" class:slid={slid > 0} class:sliding>
    <div class="cards" class:led={led.at !== null} style:--columns={COLUMNS} style:transform="translateY(calc({-slid} * (var(--row) + var(--gap))))">
      {#each items as each, i (each.card.key)}
        {@const { column, row, columns, rows } = spots[i]}
        <div class="spot" data-spot="feed {i}" class:chosen={open && i === at} class:cut={!sliding && row < slid && row + rows > slid} style:--gone={slid - row} style:grid-area="{row + 1} / {column + 1} / span {rows} / span {columns}">
          <FeedCard item={each} size={rows > 1 ? "large" : columns > 2 ? "wide" : "small"} order={i} {open} focused={open && i === at} />
        </div>
      {/each}
    </div>
  </div>
</section>

{#if level === "glass" && item}
  <h2>{card?.kind === "recap" ? headlineOf(item) : item.game.title}</h2>
  {#if card?.kind === "update"}
    {#key card.key}
      <PatchNotesReader notes={card.notes} onStep={updates.length > 1 ? stepUpdate : null} onClose={leaveCard} />
    {/key}
  {:else if card?.kind === "recap"}
    <RecapReader recap={card} {games} onClose={leaveCard} />
  {/if}
{:else if level === "pictures" && (card?.kind === "memory" || card?.kind === "pictures")}
  <ScreenshotViewer shots={card.screenshots} bind:at={picture} onClose={leaveCard} />
{/if}

<style>
  .feed {
    /* One row of the grid, and where its first stands while the feed is open:
       two rows and the top of a third fit under it, the art has the rest. */
    --row: 28.4vh;
    --top: 36vh;
    /* How much of the cards looks in from under the row: plain tiles, their art and what they say come as they open. */
    --peek: 2.8vh;
    position: absolute;
    inset: 0;
    pointer-events: none;
    /* Out of sight under the screen. */
    transform: translateY(calc(100vh - var(--top) + 3vh));
    visibility: hidden;
    transition:
      transform var(--motion-scene) var(--ease-scene),
      opacity var(--motion-scene) var(--ease-scene),
      visibility 0s var(--motion-scene);
  }

  .peeking,
  .open {
    visibility: visible;
    transition:
      transform var(--motion-scene) var(--ease-scene),
      opacity var(--motion-scene) var(--ease-scene),
      visibility 0s;
  }

  .peeking {
    transform: translateY(calc(100vh - var(--top) - var(--peek)));
  }

  .open {
    transform: none;
  }

  /* A card has opened, or a game's page: the cards make way. */
  .behind,
  .paged {
    transform: translateY(3vh);
    opacity: 0;
    transition-duration: var(--motion-element);
    transition-timing-function: var(--ease-leave);
  }

  /* Under the heading and the cards the art darkens, so both read on any of it. */
  .shade {
    position: absolute;
    inset: 12vh 0 0;
    background: linear-gradient(transparent, rgb(0 0 0 / 0.5) 18vh, rgb(0 0 0 / 0.6));
    opacity: 0;
    transition: opacity var(--motion-scene) var(--ease-scene);
  }

  .open .shade {
    opacity: 1;
  }

  /* As the row's own title stands, so the two change places. */
  .heading {
    position: absolute;
    left: 0;
    right: 0;
    bottom: calc(100vh - var(--top) + 3.2vh);
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 4vh;
    margin: 0 var(--edge);
    opacity: 0;
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .open .heading {
    opacity: 1;
  }

  h1 {
    min-width: 0;
    margin: 0;
    overflow: clip;
    overflow-clip-margin: 3vh;
    font-size: 3.4vh;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* Where the grid is seen: rows slid up fade out under the heading. */
  .window {
    position: absolute;
    inset: calc(var(--top) - 2.6vh) 0 0;
    padding: 2.6vh var(--edge) 0;
    overflow: hidden;
  }

  .slid {
    clip-path: inset(1.1vh 0 0);
  }

  .slid.sliding {
    clip-path: none;
    mask-image: linear-gradient(transparent 1.1vh, #000 2.6vh);
  }

  .cards {
    display: grid;
    grid-template-columns: repeat(var(--columns), minmax(0, 1fr));
    grid-auto-rows: var(--row);
    gap: var(--gap);
    will-change: transform;
    transition: transform var(--motion-scene) var(--ease-scene);
  }

  .cards.led {
    transition-duration: var(--motion-micro);
    transition-timing-function: var(--ease-out);
  }

  .spot {
    pointer-events: auto;
  }

  /* Its rows that have slid up, faded out as by the grid's own mask. */
  .cut {
    --edge-at: calc(var(--gone) * (var(--row) + var(--gap)));
    mask-image: linear-gradient(transparent calc(var(--edge-at) - 1.5vh), #000 var(--edge-at));
  }

  /* The chosen card is over its neighbours as it grows. */
  .chosen {
    z-index: 1;
  }

  /* The game's name over what is read, as on its page. */
  h2 {
    position: absolute;
    top: 5vh;
    left: var(--edge);
    margin: 0;
    font-size: 2.4vh;
    font-weight: 700;
  }
</style>
