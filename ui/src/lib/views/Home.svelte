<script lang="ts">
  import Backdrop from "../components/Backdrop.svelte";
  import Cover from "../components/Cover.svelte";
  import { onAction, type Action } from "../input";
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
  const position = $derived(Math.min(index, games.length));
  const focusedGame = $derived(games[position] ?? null);

  // The background follows focus after a short pause, so scrolling fast
  // through the shelf does not load every hero image along the way.
  const BACKDROP_DELAY_MS = 150;
  let backdropGame = $state<Game | null>(null);
  $effect(() => {
    const game = focusedGame;
    const timer = setTimeout(() => (backdropGame = game), BACKDROP_DELAY_MS);
    return () => clearTimeout(timer);
  });

  let shelf: HTMLElement;
  $effect(() => {
    shelf.children[position]?.scrollIntoView({ inline: "nearest", block: "nearest", behavior: "smooth" });
  });

  $effect(() => onAction(handle));

  function handle(action: Action) {
    switch (action) {
      case "left":
        index = Math.max(position - 1, 0);
        break;
      case "right":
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
  <Backdrop game={backdropGame} />

  <section class="bottom">
    <h1 class="title">{focusedGame?.title ?? "Add games"}</h1>
    <div class="shelf" bind:this={shelf}>
      {#each games as game, i (game.id)}
        <Cover {game} focused={i === position} pulsing={game.id === launchingId} />
      {/each}
      <div class="add" class:focused={position === games.length} aria-label="Add games">+</div>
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
    display: flex;
    gap: var(--gap);
    /* Room for the focused cover to grow without being clipped. */
    padding: 2.5vh var(--edge);
    scroll-padding-inline: var(--edge);
    overflow: hidden;
  }

  .add {
    flex: none;
    display: grid;
    place-items: center;
    height: var(--cover-height);
    aspect-ratio: 2 / 3;
    border-radius: var(--radius);
    background: rgb(255 255 255 / 0.08);
    color: var(--text-dim);
    font-size: 8vh;
    font-weight: 200;
    outline: 0.35vh solid transparent;
    outline-offset: 0.5vh;
    transition:
      transform 140ms ease-out,
      outline-color 140ms ease-out;
  }

  .add.focused {
    transform: scale(1.07);
    outline-color: var(--accent);
    color: var(--text);
  }
</style>
