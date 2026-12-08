<script lang="ts">
  import Cover from "../components/Cover.svelte";
  import { byFirstLetter } from "../grouping";
  import { onAction, type Action } from "../input";
  import { nextInDirection } from "../navigation";
  import type { Game } from "../types";

  interface Props {
    games: Game[];
    libraryIds: ReadonlySet<string>;
    onToggle: (game: Game) => void;
    onBack: () => void;
  }

  let { games, libraryIds, onToggle, onBack }: Props = $props();

  const sections = $derived(byFirstLetter(games));
  // Same order as the covers appear on screen.
  const ordered = $derived(sections.flatMap((section) => section.games));

  let index = $state(0);
  let list: HTMLElement;

  const items = () => [...list.querySelectorAll<HTMLElement>("[data-nav]")];

  $effect(() => {
    items()[index]?.scrollIntoView({ block: "center", behavior: "smooth" });
  });

  $effect(() => onAction(handle));

  function handle(action: Action) {
    switch (action) {
      case "confirm":
        if (ordered[index]) onToggle(ordered[index]);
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

<main class="add-games" bind:this={list}>
  <header>
    <h1>Add games</h1>
    <p class="hint">A add or remove · B back</p>
  </header>

  {#each sections as section (section.letter)}
    <section>
      <h2>{section.letter}</h2>
      <div class="grid">
        {#each section.games as game (game.id)}
          <Cover {game} focused={ordered[index]?.id === game.id} lowered={!libraryIds.has(game.id)} />
        {/each}
      </div>
    </section>
  {:else}
    <p class="empty">No installed games found.</p>
  {/each}
</main>

<style>
  .add-games {
    position: fixed;
    inset: 0;
    padding: 6vh var(--edge) 10vh;
    overflow-y: auto;
    scrollbar-width: none;
    background: var(--bg);
  }

  header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
  }

  h1 {
    margin: 0;
    font-size: 3.4vh;
    font-weight: 600;
  }

  .hint,
  .empty {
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
    gap: var(--gap);
    padding: 1.2vh 0;
  }
</style>
