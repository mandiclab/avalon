<script lang="ts">
  import type { ShelfTheme } from "../shelfThemes.svelte";
  import type { Game } from "../types";
  import GameCase from "./GameCase.svelte";

  // The first box ever drawn costs the graphics card a fifth of a second (it
  // prepares how to draw it), which would be seen as a hitch on the first step
  // down to its shelf. So one of each kind in use is drawn while avalon wakes,
  // behind the black of its boot screen, too faint to be seen. And so is the
  // frosted glass behind the other screens, which held up the first of them.
  // `game` is any game: its cover is what is drawn.
  let { themes, game }: { themes: ShelfTheme[]; game: Game | null } = $props();

  const kinds = $derived(themes.flatMap((theme) => (theme.case ? [{ theme, box: theme.case }] : [])));
</script>

<div class="warmup" aria-hidden="true">
  {#each kinds as { theme, box } (theme.id)}
    <GameCase {game} {box} />
    <GameCase {game} {box} chosen opens />
    {#if theme.mark}<img src={theme.mark} alt="" />{/if}
  {/each}
</div>
<div class="glass" aria-hidden="true"></div>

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

  /* As App.svelte's. */
  .glass {
    position: fixed;
    inset: 0;
    background: rgb(6 8 16 / 0.35);
    backdrop-filter: blur(4.5vh) saturate(1.15);
    opacity: 0.004;
    pointer-events: none;
  }

  img {
    height: 3.6vh;
    filter: drop-shadow(0 0.2vh 0.8vh rgb(0 0 0 / 0.5));
  }
</style>
