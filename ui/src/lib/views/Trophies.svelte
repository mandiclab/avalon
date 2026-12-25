<script lang="ts">
  import { untrack } from "svelte";
  import { cue } from "../audio";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import TopVeil from "../components/TopVeil.svelte";
  import Trophy from "../components/Trophy.svelte";
  import TrophyInHand from "../components/TrophyInHand.svelte";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { textRise } from "../motion";
  import { Led, takeSpots } from "../pointer.svelte";
  import { glide, type Glider } from "../scroll";
  import { HIDE } from "../shapes";
  import { stage } from "../stage.svelte";
  import { readTrophies, storyOf, trophies } from "../trophies.svelte";
  import { metalOf, Studio } from "../trophy/studio";
  import type { Game, GameId } from "../types";

  // The cabinet: every game with all its achievements has its trophy on a
  // shelf of glass, the last won first. The chosen one turns, with its name and
  // the day it was won on top; A takes it in the hands. Those put away stand
  // behind a small card at the end of the last shelf.
  interface Props {
    games: Map<GameId, Game>;
    /** The trophy the cursor is on, kept for coming back. */
    focus: GameId | null;
    run: (task: () => Promise<unknown>) => Promise<void>;
    onOptions: (game: Game, hidden: boolean) => void;
    onBack: () => void;
  }

  let { games, focus = $bindable(null), run, onOptions, onBack }: Props = $props();

  const COLUMNS = 6;
  /** One shelf, and where the first begins (vh): two of them fill the screen. */
  const SHELF_VH = 41;
  const TOP_VH = 17.5;
  /** What scrolls up is gone before the name on top, between these (vh). */
  const FADE = { from: 18, gone: 15.6 };
  /** The cursor's name for the card of those put away. */
  const CARD = "hidden";

  untrack(() => run(async () => {
    await readTrophies();
    // It stands there by now; how rare what was never heard of is comes in after it.
    await readTrophies(true);
  }));

  let studio = $state.raw<Studio | null>(null);
  /** One more each time the graphics card let go of the last one. */
  let opened = $state(0);
  $effect(() => {
    void opened;
    let one: Studio | null = null;
    let there = true;
    run(async () => {
      one = await Studio.open(() => opened++);
      if (there) studio = one;
      else one.close();
    });
    return () => {
      there = false;
      studio = null;
      one?.close();
    };
  });

  const all = $derived(
    (trophies.all ?? []).flatMap((trophy, i, { length }) => {
      const game = games.get(trophy.game);
      return game ? [{ id: trophy.game, game, story: storyOf(game, trophy, length - i), metal: metalOf(trophy.rarest?.percent ?? null) }] : [];
    }),
  );
  /** Those put away are looked at. */
  let away = $state(false);
  const putAway = $derived(all.filter(({ id }) => trophies.hidden.includes(id)));
  const shown = $derived(away ? putAway : all.filter(({ id }) => !trophies.hidden.includes(id)));
  const card = $derived(!away && putAway.length > 0);
  const count = $derived(shown.length + (card ? 1 : 0));
  /** Where the cursor was last, for when what it was on goes. */
  let last = $state(0);
  const at = $derived.by(() => {
    if (card && focus === CARD) return shown.length;
    const found = shown.findIndex(({ id }) => id === focus);
    return found >= 0 ? found : Math.max(Math.min(last, count - 1), 0);
  });
  const chosen = $derived(shown[at]);
  const onCard = $derived(card && at === shown.length);
  const rows = $derived(Math.ceil(count / COLUMNS));
  const row = $derived(Math.floor(at / COLUMNS));

  let inHand = $state(false);
  let reading = $state(false);
  // The last one was taken out again.
  $effect(() => {
    if (away && putAway.length === 0) untrack(() => leaveAway());
  });

  // The shelf with the cursor is the lower of the two on the screen, but for the first one.
  let sheet: HTMLElement;
  let glider: Glider | undefined;
  let screenHeight = $state(window.innerHeight);
  let sheetHeight = $state(0);
  /** Two fingers take the cabinet anywhere. */
  const led = new Led(
    () => (Math.max(row - 1, 0) * SHELF_VH * screenHeight) / 100,
    () => sheetHeight - screenHeight,
  );
  /** The shelf in the middle of the screen, or the one with the cursor. */
  const middle = $derived(led.at === null ? row : Math.round((led.now / screenHeight) * (100 / SHELF_VH)) + 1);
  $effect(() => {
    glider ??= glide(sheet);
    glider.to(led.now, led.at !== null);
  });
  $effect(() => () => glider?.stop());

  $effect(() => {
    if (inHand) return;
    const stops = [
      onAction(handle),
      takeSpots({ root: () => sheet, here: () => `${at}`, choose: (spot) => to(Number(spot)), scroll: (_, y) => led.by(y), led }),
    ];
    return () => stops.reverse().forEach((stop) => stop());
  });

  function handle(action: Action) {
    switch (action) {
      case "left":
      case "right":
        return to(at + (action === "left" ? -1 : 1));
      case "up":
        return to(at - COLUMNS);
      case "down":
        // Onto a shorter shelf: its last place.
        return row < rows - 1 ? to(Math.min(at + COLUMNS, count - 1)) : cue("bump");
      case "confirm":
        if (onCard) {
          cue("enter");
          led.free();
          [away, last, focus] = [true, 0, null];
        } else if (chosen && studio) {
          cue("enter");
          inHand = true;
        } else cue("bump");
        return;
      case "options":
        return options();
      case "back":
        if (!away) return onBack();
        cue("leave");
        return leaveAway();
      default:
        cue("bump");
    }
  }

  function to(next: number) {
    if (next < 0 || next >= count) return cue("bump");
    last = next;
    focus = shown[next]?.id ?? CARD;
  }

  function leaveAway() {
    led.free();
    [away, focus] = [false, putAway.length > 0 ? CARD : null];
    last = Math.max(count - 1, 0);
  }

  function options() {
    if (chosen) onOptions(chosen.game, away);
    else cue("bump");
  }

  function step(by: 1 | -1) {
    if (!shown[at + by]) return cue("bump");
    cue("move");
    to(at + by);
  }

  // Taken off its shelf from the hands: there is nothing in them any more.
  const held = $derived(inHand ? chosen : undefined);
  let heldId: GameId | undefined;
  $effect(() => {
    if (heldId && !shown.some(({ id }) => id === heldId)) inHand = false;
    heldId = held?.id;
  });

  const title = $derived(onCard ? say.trophies.hidden : (chosen?.game.title ?? say.places.trophies));
  const line = $derived.by(() => {
    if (onCard) return say.trophies.putAway(putAway.length);
    if (!chosen) return trophies.all ? say.trophies.none : "";
    return chosen.story.day ? say.trophies.completedOn(chosen.story.day) : say.trophies.completed;
  });
  const hints = $derived.by((): Hint[] => {
    const back: Hint = { button: "back", label: say.common.back };
    if (held)
      return [
        { button: "turn", label: say.home.rotate },
        { button: "zoom", label: say.common.zoom },
        { button: "confirm", label: reading ? say.trophies.front : say.trophies.readBack },
        { button: "bumpers", label: say.viewMenu.next },
        back,
      ];
    if (onCard) return [{ button: "confirm", label: say.common.open }, back];
    if (!chosen) return [back];
    return [{ button: "confirm", label: say.trophies.inspect }, { button: "options", label: say.common.options }, back];
  });
</script>

<svelte:window bind:innerHeight={screenHeight} />

<main class:masked={!stage.sheet} class:held style:--from="{FADE.from}vh" style:--gone="{FADE.gone}vh">
  <div class="sheet" bind:this={sheet} bind:offsetHeight={sheetHeight} style:padding-top="{TOP_VH}vh" style:--shelf="{SHELF_VH}vh" style:--columns={COLUMNS}>
    {#each { length: rows }, i}
      <!-- Only the shelves on the screen, and one more each way, are filled. -->
      <section>
        {#if Math.abs(i - middle) <= 2}
          {#each shown.slice(i * COLUMNS, (i + 1) * COLUMNS) as { id, game, story, metal }, k (id)}
            {@const focused = i * COLUMNS + k === at}
            <div class="place" class:focused data-spot={i * COLUMNS + k}>
              <span class="pool"></span>
              <div class="stands">
                {#if studio}
                  {#key studio}
                    <Trophy {game} {story} {metal} {studio} turns={focused && !inHand && !stage.away && !stage.covered && stage.page === null} />
                  {/key}
                {/if}
              </div>
            </div>
          {/each}
          {#if card && i === rows - 1}
            <div class="place" class:focused={onCard} data-spot={shown.length}>
              <span class="pool"></span>
              <div class="card">
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d={HIDE} /></svg>
                <b>{putAway.length}</b>
              </div>
            </div>
          {/if}
        {/if}
      </section>
    {/each}
  </div>
</main>
<TopVeil {...FADE} />

{#if held && studio}
  {#key studio}
    <TrophyInHand
      {...held}
      {studio}
      bind:reading
      onStep={step}
      onOptions={options}
      onBack={() => {
        cue("leave");
        inHand = reading = false;
      }}
    />
  {/key}
{/if}

<header>
  <div>
    {#key title}
      <h1 in:textRise>{title}</h1>
    {/key}
    {#if !held}<p>{line}</p>{/if}
  </div>
  <div class="side">
    <Hints {hints} />
    {#if !held && shown.length > 0}
      <p>{away ? say.trophies.hidden : say.counted.trophies(shown.length)}</p>
    {/if}
  </div>
</header>

<style>
  header {
    position: fixed;
    top: 5vh;
    left: var(--edge);
    right: var(--edge);
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 4vh;
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
  }

  h1 {
    margin: 0;
    font-size: 4.2vh;
    font-weight: 600;
  }

  p {
    margin: 0.6vh 0 0;
    font-size: 2.1vh;
    font-weight: 500;
    color: var(--text-dim);
  }

  .side {
    display: flex;
    flex: none;
    flex-direction: column;
    align-items: flex-end;
  }

  main {
    position: fixed;
    inset: 0;
    overflow: hidden;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  main.held {
    opacity: 0;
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

  section {
    position: relative;
    display: grid;
    grid-template-columns: repeat(var(--columns), 1fr);
    height: var(--shelf);
    margin: 0 var(--edge);
  }

  /* The glass it all stands on, seen from a little above, and its near edge, which catches the light. */
  section::before,
  section::after {
    content: "";
    position: absolute;
    left: -3vw;
    right: -3vw;
  }

  section::before {
    bottom: 2.6vh;
    height: 5.4vh;
    background: linear-gradient(rgb(255 255 255 / 0.015), rgb(255 255 255 / 0.1));
    clip-path: polygon(2.4% 0, 97.6% 0, 100% 100%, 0 100%);
  }

  section::after {
    bottom: 2.1vh;
    height: 0.5vh;
    background: linear-gradient(to right, rgb(255 255 255 / 0.25), rgb(255 255 255 / 0.6) 30%, rgb(255 255 255 / 0.35) 60%, rgb(255 255 255 / 0.25));
  }

  .place {
    position: relative;
    z-index: 1;
    transform-origin: 50% 88%;
    transition: transform var(--motion-glide) var(--ease-glide);
  }

  .focused {
    z-index: 2;
    transform: scale(1.13);
  }

  .stands,
  .pool,
  .card {
    position: absolute;
    left: 50%;
    transform: translateX(-50%);
  }

  .stands {
    bottom: 1.4vh;
    width: 34vh;
    height: 38vh;
  }

  /* Light behind the chosen one. */
  .pool {
    bottom: 1vh;
    width: 44vh;
    height: 44vh;
    background: radial-gradient(closest-side, rgb(214 226 255 / 0.3), rgb(190 208 255 / 0.1) 50%, transparent);
    opacity: 0;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .focused .pool {
    opacity: 1;
  }

  .card {
    bottom: 5.6vh;
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 1vh;
    width: 15vh;
    height: 15vh;
    background: rgb(20 23 31 / 0.88);
    box-shadow: inset 0 0 0 0.12vh rgb(255 255 255 / 0.3);
  }

  .card::after {
    content: "";
    position: absolute;
    inset: 0;
    outline: 0.35vh solid #fff;
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .focused .card::after {
    opacity: 1;
  }

  svg {
    width: 5vh;
    height: 5vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.2;
  }

  b {
    font-size: 2.6vh;
    font-weight: 600;
  }
</style>
