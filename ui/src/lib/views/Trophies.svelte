<script lang="ts">
  import { untrack } from "svelte";
  import { cue } from "../audio";
  import Hints from "../components/Hints.svelte";
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import TopVeil from "../components/TopVeil.svelte";
  import Trophy from "../components/Trophy.svelte";
  import { day } from "../format";
  import { onAction, type Action } from "../input";
  import { glide, type Glider } from "../scroll";
  import { stage } from "../stage.svelte";
  import { readTrophies, trophies } from "../trophies.svelte";
  import type { Game, GameId } from "../types";

  // The cabinet: every game with all its achievements has its trophy on a
  // shelf, the newest first, with its name and the day it was won. A opens the
  // game's page on its achievements.
  interface Props {
    games: Map<GameId, Game>;
    /** The trophy the cursor is on, kept for coming back. */
    focus: GameId | null;
    run: (task: () => Promise<unknown>) => Promise<void>;
    onOpen: (game: Game) => void;
    onBack: () => void;
  }

  let { games, focus = $bindable(null), run, onOpen, onBack }: Props = $props();

  const COLUMNS = 6;
  /** One shelf: the trophies on it, and their names under it (vh). */
  const SHELF_VH = 35;
  /** Where the first shelf begins, and what is left under the last (vh). */
  const TOP_VH = 16;
  const BOTTOM_VH = 6;
  /** What scrolls up is gone before the name of the screen, between these (vh). */
  const FADE = { from: 17, gone: 12 };

  untrack(() => run(readTrophies));

  const won = $derived((trophies.all ?? []).flatMap(({ game, won }) => (games.has(game) ? [{ game: games.get(game)!, won }] : [])));
  const at = $derived(Math.max(won.findIndex(({ game }) => game.id === focus), 0));
  const shelves = $derived(Array.from({ length: Math.ceil(won.length / COLUMNS) }, (_, row) => won.slice(row * COLUMNS, (row + 1) * COLUMNS)));
  const row = $derived(Math.floor(at / COLUMNS));
  const achievements = $derived(won.reduce((sum, { game }) => sum + (game.achievements?.total ?? 0), 0));

  // The shelf with the cursor stands in the middle, but for the first and last ones.
  let sheet: HTMLElement;
  let glider: Glider | undefined;
  let screenHeight = $state(window.innerHeight);
  $effect(() => {
    const whole = TOP_VH + shelves.length * SHELF_VH + BOTTOM_VH;
    const top = Math.max(Math.min(TOP_VH + (row + 0.5) * SHELF_VH - 50, whole - 100), 0);
    glider ??= glide(sheet);
    glider.to((top * screenHeight) / 100);
  });
  $effect(() => () => glider?.stop());

  $effect(() => onAction(handle));

  function handle(action: Action) {
    switch (action) {
      case "left":
      case "right":
        return to(at + (action === "left" ? -1 : 1), row);
      case "up":
        return to(at - COLUMNS, row - 1);
      case "down":
        // Onto a shorter shelf: its last trophy.
        return to(Math.min(at + COLUMNS, won.length - 1), row + 1);
      case "confirm":
        return won[at] ? onOpen(won[at].game) : cue("bump");
      case "back":
        return onBack();
      default:
        cue("bump");
    }
  }

  function to(next: number, shelf: number) {
    if (!won[next] || Math.floor(next / COLUMNS) !== shelf) return cue("bump");
    focus = won[next].game.id;
  }
</script>

<svelte:window bind:innerHeight={screenHeight} />

<header>
  <ScreenTitle place="trophies" name="Trophies" />
  <div class="side">
    <Hints hints={[...(won.length > 0 ? [{ button: "confirm" as const, label: "Open" }] : []), { button: "back", label: "Back" }]} />
    {#if won.length > 0}
      <p>{won.length} {won.length === 1 ? "game" : "games"} · {achievements.toLocaleString("en-US")} achievements</p>
    {/if}
  </div>
</header>

<main class:masked={!stage.sheet} style:--from="{FADE.from}vh" style:--gone="{FADE.gone}vh">
  <div class="sheet" bind:this={sheet} style:padding-top="{TOP_VH}vh" style:--shelf="{SHELF_VH}vh" style:--columns={COLUMNS}>
    {#each shelves as shelf, i (i)}
      <!-- Only the shelves on the screen, and one more each way, are filled. -->
      <section>
        {#if Math.abs(i - row) <= 2}
          {#each shelf as { game, won }, k (game.id)}
            <div class="place" class:focused={i * COLUMNS + k === at}>
              <div class="stands"><Trophy {game} /></div>
              <div class="edge"></div>
              <span class="name">{game.title}</span>
              {#if won}<span class="day">{day(won)}</span>{/if}
            </div>
          {/each}
        {/if}
      </section>
    {:else}
      {#if trophies.all}
        <p class="empty">Unlock every achievement of a game and its trophy stands here.</p>
      {/if}
    {/each}
  </div>
</main>
<TopVeil {...FADE} />

<style>
  header {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    z-index: 2;
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    padding: 5vh var(--edge) 0;
  }

  .side {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 0.8vh;
    padding-top: 1.2vh;
  }

  p {
    margin: 0;
    color: var(--text-dim);
    font-size: 2.1vh;
  }

  .empty {
    padding: 4vh var(--edge);
  }

  main {
    position: fixed;
    inset: 0;
    overflow: hidden;
  }

  .masked {
    mask-image: linear-gradient(transparent var(--gone), #000 var(--from));
  }

  .sheet {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    will-change: transform;
  }

  /* A shelf of glass across the whole cabinet: a thin bright edge, and the light it lets through under it. */
  section {
    position: relative;
    display: grid;
    grid-template-columns: repeat(var(--columns), 1fr);
    height: var(--shelf);
    margin: 0 var(--edge);
  }

  section::before {
    content: "";
    position: absolute;
    top: 24vh;
    left: 0;
    right: 0;
    height: 1.1vh;
    background: linear-gradient(rgb(255 255 255 / 0.13), rgb(255 255 255 / 0.03));
    border-top: 0.15vh solid rgb(255 255 255 / 0.34);
  }

  .place {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    min-width: 0;
    padding: 0 1vh;
    text-align: center;
  }

  .stands {
    display: flex;
    align-items: flex-end;
    justify-content: center;
    width: 15.6vh;
    height: 24vh;
    transform-origin: 50% 100%;
    transform: scale(0.86);
    transition: transform var(--motion-element) var(--ease-out);
  }

  .focused .stands {
    transform: scale(1.06);
  }

  /* The cursor: the edge of the shelf lights up under the chosen one. */
  .edge {
    position: absolute;
    top: 24vh;
    left: 1vh;
    right: 1vh;
    height: 0.4vh;
    background: var(--accent);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .focused .edge {
    opacity: 1;
  }

  .name,
  .day {
    max-width: 100%;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .name {
    margin-top: 2.6vh;
    font-size: 2vh;
    font-weight: 600;
    opacity: 0.75;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .focused .name {
    opacity: 1;
  }

  .day {
    margin-top: 0.4vh;
    font-size: 1.7vh;
    font-weight: 500;
    color: var(--text-dim);
  }
</style>
