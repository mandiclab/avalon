<script lang="ts">
  import type { ShelfTheme } from "../shelfThemes.svelte";
  import type { Game } from "../types";
  import GameCase from "./GameCase.svelte";

  // The first box ever drawn costs the graphics card a fifth of a second (it
  // prepares how to draw it), which would be seen as a hitch on the first step
  // down to its shelf. So one of each kind in use is drawn while avalon wakes,
  // behind the black of its boot screen, too faint to be seen.
  let { shelves }: { shelves: { theme: ShelfTheme | null; games: Game[] }[] } = $props();

  const kinds = $derived([...new Map(shelves.flatMap(({ theme, games }) => (theme?.case ? [[theme.id, { theme, box: theme.case, game: games[0] }]] : []))).values()]);
</script>

<div class="warmup" aria-hidden="true">
  {#each kinds as { theme, box, game } (theme.id)}
    <GameCase {game} {box} outlined />
    <GameCase {game} {box} chosen opens />
    {#if theme.mark}<img src={theme.mark} alt="" />{/if}
  {/each}
</div>

<style>
  .warmup {
    --cover-height: 30vh;
    position: fixed;
    inset: 0;
    display: flex;
    flex-wrap: wrap;
    align-content: flex-start;
    opacity: 0.004;
    pointer-events: none;
  }

  img {
    height: 3.6vh;
    filter: drop-shadow(0 0.2vh 0.8vh rgb(0 0 0 / 0.5));
  }
</style>
