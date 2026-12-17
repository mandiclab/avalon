<script lang="ts" module>
  /** What of the feed the player is in: none of it (the row has the cursor), its cards, a card
      opened over the art's frosted glass, or pictures over the whole screen. */
  export type FeedLevel = "closed" | "cards" | "glass" | "pictures";
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import { api } from "../api";
  import { cue } from "../audio";
  import { actionOf, headlineOf, type FeedItem } from "../feed.svelte";
  import { onAction, type Action } from "../input";
  import { textRise } from "../motion";
  import type { Game, GameId } from "../types";
  import { finds } from "../../scenes";
  import FeedCard from "./FeedCard.svelte";
  import FrostedArt from "./FrostedArt.svelte";
  import Hints from "./Hints.svelte";
  import PatchNotesReader from "./PatchNotesReader.svelte";
  import RecapReader from "./RecapReader.svelte";
  import ScreenshotViewer from "./ScreenshotViewer.svelte";

  // The feed under the home row. While the Home tile is chosen the tops of its
  // cards look in at the foot of the screen; down from there brings them up
  // into the row's place. The chosen card stays at the left edge and the rest
  // slide under it, as the row does; up or B goes back to the Home tile. A
  // opens a card right here, or goes where its news is.
  interface Props {
    items: FeedItem[];
    /** Every game, for a week that was played in several. */
    games: Map<GameId, Game>;
    /** Their tops show under the row: the cursor is on the Home tile. */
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
  }: Props = $props();

  const open = $derived(level !== "closed");
  const item = $derived(items[at] ?? null);
  const card = $derived(item?.card ?? null);
  /** The other updates, for going from one's notes to the next. */
  const updates = $derived(items.flatMap(({ card }, i) => (card.kind === "update" ? [i] : [])));
  let picture = $state(0);

  // Seen once the cursor has rested on it: passing by is not reading.
  const READ_MS = 700;
  $effect(() => {
    if (!open || !card) return;
    const { key } = card;
    const seen = setTimeout(() => api.feedSaw(key).catch(() => {}), READ_MS);
    return () => clearTimeout(seen);
  });

  // Only while it is open: then it, not the row, has the buttons.
  $effect(() => {
    if (open) return untrack(() => onAction(handle));
  });

  function handle(action: Action) {
    switch (action) {
      case "left":
      case "right": {
        const next = at + (action === "left" ? -1 : 1);
        if (!items[next]) return cue("bump");
        at = next;
        break;
      }
      case "up":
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
      case "milestone":
        return finds ? onFind(game) : onGame(game);
      case "almost":
        return onLeft(game);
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

<section class="feed" class:open class:peeking class:paged class:behind={level === "glass"} aria-hidden={!open}>
  <div class="heading">
    {#key card?.key}
      <h1 in:textRise>{item ? headlineOf(item) : ""}</h1>
    {/key}
    {#if card}
      <Hints
        hints={[
          { button: "confirm", label: actionOf(card) },
          { button: "back", label: "Back" },
        ]}
      />
    {/if}
  </div>
  <div class="cards" style:transform="translateX(calc({open ? -at : 0} * (var(--card-height) * 16 / 9 + var(--gap))))">
    {#each items as each, i (each.card.key)}
      <FeedCard item={each} focused={open && i === at} />
    {/each}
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
{:else if level === "pictures" && card?.kind === "memory"}
  <ScreenshotViewer shots={card.screenshots} bind:at={picture} onClose={leaveCard} />
{/if}

<style>
  .feed {
    --card-height: 27vh;
    /* How much of the cards looks in from under the row. */
    --peek: 8.5vh;
    position: absolute;
    left: 0;
    right: 0;
    bottom: 6vh;
    /* Out of sight under the screen. */
    transform: translateY(calc(var(--card-height) + 9vh));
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
    transform: translateY(calc(var(--card-height) + 6vh - var(--peek)));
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

  /* As the row's own title stands, so the two change places. */
  .heading {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 4vh;
    margin: 0 var(--edge) 2.6vh;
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

  .cards {
    display: flex;
    gap: var(--gap);
    padding: 0 var(--edge);
    transition: transform var(--motion-element) var(--ease-out);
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
