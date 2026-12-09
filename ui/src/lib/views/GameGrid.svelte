<script lang="ts">
  import Cover from "../components/Cover.svelte";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import { byFirstLetter } from "../grouping";
  import { onAction, type Action } from "../input";
  import { nextInDirection } from "../navigation";
  import { centreFollower } from "../scroll";
  import type { Game } from "../types";

  // Every owned game, A to Z under big letters. Used by "Add games" (A adds or
  // removes) and "Library" (A plays or installs); only the wording and what A
  // does differ.
  interface Props {
    games: Game[];
    /** Heading while nothing is focused. */
    title: string;
    /** Line under the focused game's title. */
    status: (game: Game) => string;
    /** What the buttons do for the focused game. */
    hints: (game: Game | undefined) => Hint[];
    marked?: (game: Game) => boolean;
    onConfirm: (game: Game) => void;
    onBack: () => void;
  }

  let { games, title, status, hints, marked = () => false, onConfirm, onBack }: Props = $props();

  const sections = $derived(byFirstLetter(games));
  // Same order as the covers appear on screen.
  const ordered = $derived(sections.flatMap((section) => section.games));

  let index = $state(0);
  let list: HTMLElement;

  const focused = $derived(ordered[index]);

  const items = () => [...list.querySelectorAll<HTMLElement>("[data-nav]")];

  // The grid glides after focus; created once the scroller exists.
  let follower: ReturnType<typeof centreFollower> | undefined;
  $effect(() => {
    follower ??= centreFollower(list);
    const item = items()[index];
    if (item) follower.follow(item);
  });
  $effect(() => () => follower?.stop());

  $effect(() => onAction(handle));

  function handle(action: Action) {
    switch (action) {
      case "confirm":
        if (focused) onConfirm(focused);
        break;
      case "back":
        onBack();
        break;
      default: {
        const all = items();
        const current = all[index];
        const next = current && nextInDirection(current, all, action);
        if (next) index = all.indexOf(next);
      }
    }
  }
</script>

<main class="grid-view" bind:this={list}>
  <header>
    <div>
      <h1>{focused?.title ?? title}</h1>
      <p class="status">{focused ? status(focused) : ""}</p>
    </div>
    <Hints hints={hints(focused)} />
  </header>

  {#each sections as section (section.letter)}
    <section>
      <h2>{section.letter}</h2>
      <div class="grid">
        {#each section.games as game (game.id)}
          <Cover {game} focused={focused?.id === game.id} marked={marked(game)} />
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
    padding: 6vh var(--edge) 10vh;
    overflow-y: auto;
    scrollbar-width: none;
    background: var(--bg);
  }

  /* Stays on top while the grid scrolls beneath it. Sticky offsets count from
     the scroller's content edge, so -6vh cancels its top padding. */
  header {
    position: sticky;
    top: -6vh;
    z-index: 2;
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    margin: -6vh calc(-1 * var(--edge)) 0;
    padding: 6vh var(--edge) 4vh;
    background: linear-gradient(var(--bg) 80%, transparent);
  }

  h1 {
    margin: 0;
    font-size: 3.4vh;
    font-weight: 600;
  }

  .status,
  .empty {
    margin: 0.6vh 0 0;
    color: var(--text-dim);
    font-size: 1.9vh;
  }

  h2 {
    margin: 4vh 0 1.2vh;
    font-size: 5.5vh;
    font-weight: 800;
    line-height: 1;
  }

  .grid {
    --cover-height: 24vh;
    display: flex;
    flex-wrap: wrap;
    /* Room above each row for the focused tile, which grows upwards. */
    gap: calc(var(--cover-height) * 0.12) var(--gap);
    padding: 1.2vh 0;
  }
</style>
