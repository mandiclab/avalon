<script lang="ts" module>
  import type { Game } from "../types";

  /** A group of covers under one heading. */
  export interface GridSection {
    /** Unique among the sections. */
    key: string;
    heading: string;
    /** "letter": a big bold letter (A to Z); "shelf": a shelf's name. */
    style: "letter" | "shelf";
    games: Game[];
    /** Its games can be rearranged (options > Move). */
    movable?: boolean;
    /** A shelf pinned to Home: a house beside its name. */
    pinned?: boolean;
  }
</script>

<script lang="ts">
  import { flip } from "svelte/animate";
  import Cover from "../components/Cover.svelte";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import PlaceIcon from "../components/PlaceIcon.svelte";
  import { byFirstLetter } from "../grouping";
  import { cue } from "../audio";
  import { onAction, type Action } from "../input";
  import { glide } from "../motion";
  import { nextInDirection } from "../navigation";
  import { centreFollower } from "../scroll";

  // Games as a grid of covers: A to Z under big letters (Hidden games, Merge
  // stats), or in sections (the Library, A plays or installs, shelves first).
  // Only the wording, the grouping and what A does differ.
  interface Props {
    /** Grouped A to Z under big letters, unless `sections` is given. */
    games?: Game[];
    sections?: GridSection[];
    /** Heading while nothing is focused. */
    title: string;
    /** A line about all of them, under the buttons (how many there are). */
    summary?: string;
    /** Line under the focused game's title. */
    status: (game: Game) => string;
    /** What the buttons do for the focused game. */
    hints: (game: Game | undefined) => Hint[];
    /** Games carrying the house mark (on the home row). */
    marked?: (game: Game) => boolean;
    /** What the mark is: the house, or a tick while games are put on a shelf. */
    mark?: "home" | "tick";
    onConfirm: (game: Game, section: GridSection) => void;
    onBack: () => void;
    /** The options button on a game; `movable` when its section can be rearranged. */
    /** The options button on a game: with whether its section can be rearranged, and the section's key. */
    onOptions?: (game: Game, movable: boolean, section: string) => void;
    /** A game was moved within its section: the section's new order. */
    onMoved?: (section: GridSection, games: Game[]) => void;
    /** What has focus (bindable, so coming back to the screen lands there again). */
    focusKey?: string | null;
  }

  let {
    games = [],
    sections: given,
    title,
    summary = "",
    status,
    hints,
    marked = () => false,
    mark = "home",
    onConfirm,
    onBack,
    onOptions,
    onMoved,
    focusKey = $bindable(null),
  }: Props = $props();

  // While a game is carried (options > Move): its section's order on screen.
  let carrying = $state<{ key: string; games: Game[] } | null>(null);
  // Carried while the right trigger is held: letting go puts it down.
  let grabbed = false;

  const sections = $derived.by(() => {
    const all: GridSection[] =
      given ?? byFirstLetter(games).map(({ letter, games }) => ({ key: letter, heading: letter, style: "letter", games }));
    return all
      .filter((section) => section.games.length > 0)
      .map((section) => (carrying?.key === section.key ? { ...section, games: carrying.games } : section));
  });

  // Every cover focus can rest on, in screen order.
  type Entry = { key: string; section: GridSection; game: Game };
  const entries = $derived(
    sections.flatMap((section): Entry[] =>
      section.games.map((game) => ({ key: `${section.key}/${game.id}`, section, game })),
    ),
  );

  // Focus is kept by identity, so it survives games moving or the list changing.
  // When its game leaves the list (hidden), focus moves on to the next game, or
  // the one before at the end.
  let lastIndex = 0;
  const index = $derived.by(() => {
    const at = entries.findIndex((entry) => entry.key === focusKey);
    return at !== -1 ? at : Math.max(Math.min(lastIndex, entries.length - 1), 0);
  });
  const entry = $derived(entries[index]);
  const focused = $derived(entry?.game);
  $effect(() => {
    lastIndex = index;
    if (entry && focusKey !== null && focusKey !== entry.key) focusKey = entry.key;
  });

  let list: HTMLElement;
  const items = () => [...list.querySelectorAll<HTMLElement>("[data-key]")];

  // The grid glides after focus; created once the scroller exists.
  let follower: ReturnType<typeof centreFollower> | undefined;
  $effect(() => {
    follower ??= centreFollower(list);
    void entries.length;
    const item = items()[index];
    if (item) follower.follow(item);
  });
  $effect(() => () => follower?.stop());

  $effect(() => onAction(handle));

  /** Options > Move on the focused game: picks it up within its section. */
  export function move() {
    if (!entry?.game || !entry.section.movable) return;
    focusKey = entry.key;
    carrying = { key: entry.section.key, games: [...entry.section.games] };
    grabbed = false;
    cue("pickup");
  }

  function handle(action: Action) {
    if (carrying) return carry(action, carrying);
    switch (action) {
      case "confirm":
        if (focused) onConfirm(focused, entry.section);
        break;
      case "back":
        onBack();
        break;
      case "options":
        if (focused && onOptions) onOptions(focused, entry.section.movable ?? false, entry.section.key);
        break;
      case "grab":
        if (!entry?.game || !entry.section.movable) return cue("bump");
        move();
        grabbed = true;
        break;
      case "drop":
      case "pause":
      case "previous":
      case "next":
        break;
      default: {
        const all = items();
        const current = all[index];
        const next = current && nextInDirection(current, all, action);
        if (next) focusKey = next.dataset.key ?? null;
        else cue("bump");
      }
    }
  }

  // Left/right swap with the neighbour; up/down jump to the cover above or
  // below. Covers never leave their section.
  function carry(action: Action, held: { key: string; games: Game[] }) {
    const game = entry?.game;
    if (!game) return;
    const from = held.games.indexOf(game);
    switch (action) {
      case "left":
      case "right":
      case "up":
      case "down": {
        let to = from;
        if (action === "left" || action === "right") to += action === "left" ? -1 : 1;
        else {
          const all = items();
          const target = nextInDirection(all[index], all, action)?.dataset.key;
          to = held.games.findIndex((other) => `${held.key}/${other.id}` === target);
        }
        if (to < 0 || to >= held.games.length || to === from) return cue("bump");
        const next = [...held.games];
        next.splice(to, 0, ...next.splice(from, 1));
        carrying = { key: held.key, games: next };
        break;
      }
      case "drop":
        // Only the trigger that picked it up puts it down.
        if (!grabbed) break;
      // falls through
      case "confirm":
      case "options": {
        const section = sections.find((section) => section.key === held.key);
        if (section) onMoved?.(section, held.games);
        carrying = null;
        cue("drop");
        break;
      }
      case "back":
        carrying = null;
        break;
    }
  }

  const shownHints = $derived(
    carrying
      ? [
          { button: "move", label: "Move" },
          { button: "confirm", label: "Place" },
          { button: "back", label: "Cancel" },
        ]
      : hints(focused),
  ) as Hint[];
</script>

<!-- Fixed above the scroller, which fades covers out beneath it. -->
<header>
  <div>
    <h1>{focused?.title ?? title}</h1>
    <p class="status">{focused ? status(focused) : ""}</p>
  </div>
  <div class="side">
    <Hints hints={shownHints} />
    {#if summary}<p class="status">{summary}</p>{/if}
  </div>
</header>

<main class="grid-view" bind:this={list}>
  {#each sections as section (section.key)}
    <section>
      <h2 class={section.style}>
        {section.heading}
        {#if section.pinned}
          <!-- Pinned to Home: the Home tile's house, as a line, beside the name. -->
          <span class="pinned" aria-label="Pinned to home"><PlaceIcon place="home" /></span>
        {/if}
      </h2>
      <div class="grid">
        {#each section.games as game (game.id)}
          {@const key = `${section.key}/${game.id}`}
          <div
            class="slot"
            class:carried={carrying !== null && entry?.key === key}
            data-key={key}
            animate:flip={glide}
          >
            <Cover
              {game}
              focused={entry?.key === key}
              held={carrying !== null && entry?.key === key}
              marked={marked(game)}
              {mark}
            />
          </div>
        {/each}
      </div>
    </section>
  {:else}
    <p class="empty">No games found.</p>
  {/each}
</main>

<style>
  .grid-view {
    position: fixed;
    inset: 0;
    padding: 17vh var(--edge) 10vh;
    overflow-y: auto;
    scrollbar-width: none;
    /* Covers scrolling up fade out before they reach the header, so the theme
       shows through instead of a solid band. */
    mask-image: linear-gradient(transparent 14vh, #000 21vh);
  }

  header {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    z-index: 2;
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    padding: 6vh var(--edge) 0;
  }

  h1 {
    margin: 0;
    font-size: 3.4vh;
    font-weight: 600;
  }

  .side {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
  }

  .status,
  .empty {
    margin: 0.6vh 0 0;
    color: var(--text-dim);
    font-size: 1.9vh;
  }

  h2 {
    width: fit-content;
    margin: 4vh 0 1.2vh;
    line-height: 1;
  }

  h2.letter {
    font-size: 5.5vh;
    font-weight: 800;
  }

  h2.shelf {
    display: flex;
    align-items: center;
    gap: 1.4vh;
    font-size: 3vh;
    font-weight: 700;
  }

  .pinned {
    --stroke: 1.8;
    width: 2.8vh;
    height: 2.8vh;
  }

  .grid {
    --cover-height: 24vh;
    display: flex;
    flex-wrap: wrap;
    /* Room above each row for the focused tile, which grows upwards. */
    gap: calc(var(--cover-height) * 0.12) var(--gap);
    padding: 1.2vh 0;
  }

  .slot {
    display: flex;
  }

  /* The carried game rides above the others: they pass underneath. */
  .carried {
    position: relative;
    z-index: 2;
  }
</style>
