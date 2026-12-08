<script lang="ts">
  import Backdrop from "../components/Backdrop.svelte";
  import Cover from "../components/Cover.svelte";
  import Tile from "../components/Tile.svelte";
  import { onAction, type Action } from "../input";
  import { textRise } from "../motion";
  import type { Game } from "../types";

  interface Props {
    games: Game[];
    launchingId: string | null;
    /** What has focus: a game id, ADD_TILE, or null for the first tile. Bindable so
        the parent can restore it when coming back to this view. */
    focus?: string | null;
    onLaunch: (game: Game) => void;
    onAddGames: () => void;
  }

  const ADD_TILE = "add";

  let { games, launchingId, focus = $bindable(null), onLaunch, onAddGames }: Props = $props();

  // Positions 0..games.length-1 are games; games.length is the "add" tile at the end.
  // Focus is kept by identity, so it survives games being added or removed.
  const position = $derived(
    focus === ADD_TILE ? games.length : Math.max(games.findIndex((game) => game.id === focus), 0),
  );
  const focusAt = (next: number) => (focus = games[next]?.id ?? ADD_TILE);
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
        focusAt(Math.max(position - 1, 0));
        break;
      case "right":
        focusAt(Math.min(position + 1, games.length));
        break;
      case "confirm":
        if (focusedGame) {
          onLaunch(focusedGame);
        } else {
          focus = ADD_TILE;
          onAddGames();
        }
        break;
    }
  }
</script>

<main class="home">
  <Backdrop game={backdropGame} />

  <section class="bottom">
    {#key position}
      <h1 class="title" in:textRise>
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
    transition: transform var(--motion-element) var(--ease-out);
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
