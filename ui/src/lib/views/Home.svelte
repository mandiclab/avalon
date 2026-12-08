<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { fly } from "svelte/transition";
  import Backdrop from "../components/Backdrop.svelte";
  import Cover from "../components/Cover.svelte";
  import Tile from "../components/Tile.svelte";
  import { onAction, type Action } from "../input";
  import type { Heading } from "../motion";
  import type { Game } from "../types";

  interface Props {
    games: Game[];
    launchingId: string | null;
    onLaunch: (game: Game) => void;
    onAddGames: () => void;
  }

  let { games, launchingId, onLaunch, onAddGames }: Props = $props();

  // Positions 0..games.length-1 are games; games.length is the "add" tile at the end.
  let index = $state(0);
  let heading = $state<Heading>(1);
  const position = $derived(Math.min(index, games.length));
  const focusedGame = $derived(games[position] ?? null);

  // The background follows focus after a short pause, so scrolling fast
  // through the shelf does not load and animate every hero along the way.
  const BACKDROP_DELAY_MS = 100;
  let backdropGame = $state<Game | null>(null);
  $effect(() => {
    const game = focusedGame;
    const timer = setTimeout(() => (backdropGame = game), BACKDROP_DELAY_MS);
    return () => clearTimeout(timer);
  });

  $effect(() => onAction(handle));

  function handle(action: Action) {
    switch (action) {
      case "left":
        heading = -1;
        index = Math.max(position - 1, 0);
        break;
      case "right":
        heading = 1;
        index = Math.min(position + 1, games.length);
        break;
      case "confirm":
        if (focusedGame) onLaunch(focusedGame);
        else onAddGames();
        break;
    }
  }
</script>

<main class="home">
  <Backdrop game={backdropGame} {heading} />

  <section class="bottom">
    {#key position}
      <h1 class="title" in:fly={{ y: 12, duration: 260, easing: cubicOut }}>
        {focusedGame?.title ?? "Add games"}
      </h1>
    {/key}
    <div class="shelf">
      <!-- The focused tile stays anchored at the left edge; the row slides under it. -->
      <div class="track" style:--position={position}>
        {#each games as game, i (game.id)}
          <Cover {game} focused={i === position} pulsing={game.id === launchingId} />
        {/each}
        <Tile focused={position === games.length} label="Add games">
          <span class="plus">+</span>
        </Tile>
      </div>
    </div>
  </section>
</main>

<style>
  .home {
    position: fixed;
    inset: 0;
  }

  .bottom {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 5vh;
  }

  .title {
    margin: 0 var(--edge) 1vh;
    font-size: 3.4vh;
    font-weight: 600;
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .shelf {
    --cover-height: 30vh;
    /* Room for the focused tile to grow without being clipped. */
    padding: 3.5vh var(--edge) 1vh;
    overflow: hidden;
  }

  .track {
    display: flex;
    gap: var(--gap);
    /* One step = one tile width (2:3 of its height) plus the gap. */
    transform: translateX(calc(var(--position) * -1 * (var(--cover-height) * 2 / 3 + var(--gap))));
    transition: transform 240ms cubic-bezier(0.22, 1, 0.36, 1);
  }

  .plus {
    display: grid;
    place-items: center;
    height: 100%;
    color: var(--text);
    font-size: 8vh;
    font-weight: 200;
  }
</style>
