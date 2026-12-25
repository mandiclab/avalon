<script lang="ts">
  import { flip } from "svelte/animate";
  import { cue } from "../audio";
  import Hints from "../components/Hints.svelte";
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import Switch from "../components/Switch.svelte";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { glide } from "../motion";
  import { Led, takeSpots } from "../pointer.svelte";
  import type { Shelf } from "../types";

  // The Library's shelves (Steam collections), one row each like Settings: its
  // name, how many games, and a pill switch to show or hide it. Up/down choose,
  // A shows or hides, the options button opens the shelf's options (Move, Pin
  // to home); holding the right trigger picks it up to move it up or down.
  interface Props {
    shelves: Shelf[];
    onToggle: (shelf: Shelf) => void;
    onOptions: (shelf: Shelf) => void;
    onReorder: (shelves: Shelf[]) => void;
    onBack: () => void;
  }

  let { shelves, onToggle, onOptions, onReorder, onBack }: Props = $props();

  let focusId = $state<string | null>(null);
  // While a shelf is carried: the order on screen, saved when it is put down.
  let draft = $state<Shelf[] | null>(null);
  // Carried while the right trigger is held: letting go puts it down.
  let grabbed = false;
  const rows = $derived(draft ?? shelves);
  const index = $derived(Math.max(rows.findIndex((shelf) => shelf.id === focusId), 0));

  /** Options > Move: picks the shelf up. */
  export function move(id: string) {
    focusId = id;
    draft = [...rows];
    grabbed = false;
    cue("pickup");
  }

  /** Rows gone up; two fingers take them anywhere. */
  const led = new Led(() => Math.max(index - 4, 0), () => rows.length - 7.5);
  let list: HTMLElement;
  $effect(() => {
    const stops = [
      onAction(handle),
      takeSpots({
        root: () => list,
        here: () => rows[index]?.id,
        carries: () => draft !== null,
        choose: (id) => {
          const to = rows.findIndex((shelf) => shelf.id === id);
          if (!draft) focusId = id;
          else if (to !== -1) {
            const next = [...draft];
            next.splice(to, 0, ...next.splice(index, 1));
            draft = next;
          }
        },
        scroll: (_, y) => led.by((y / innerHeight) * (100 / 10.2)),
        led,
      }),
    ];
    return () => stops.reverse().forEach((stop) => stop());
  });

  function handle(action: Action) {
    if (draft) return carry(action, draft);
    switch (action) {
      case "up":
      case "down": {
        const next = Math.min(Math.max(index + (action === "up" ? -1 : 1), 0), rows.length - 1);
        if (next === index) cue("bump");
        focusId = rows[next]?.id ?? null;
        break;
      }
      case "left":
      case "right":
        cue("bump");
        break;
      case "confirm": {
        const shelf = rows[index];
        if (!shelf) return;
        cue(shelf.hidden ? "toggleOn" : "toggleOff");
        onToggle(shelf);
        break;
      }
      case "options":
        if (!rows[index]) return cue("bump");
        onOptions(rows[index]);
        break;
      case "grab":
        if (!rows[index]) return cue("bump");
        focusId = rows[index].id;
        draft = [...rows];
        grabbed = action === "grab";
        cue("pickup");
        break;
      case "back":
        onBack();
        break;
    }
  }

  function carry(action: Action, order: Shelf[]) {
    switch (action) {
      case "up":
      case "down": {
        const to = index + (action === "up" ? -1 : 1);
        if (to < 0 || to >= order.length) return cue("bump");
        const next = [...order];
        [next[index], next[to]] = [next[to], next[index]];
        draft = next;
        break;
      }
      case "drop":
        // Only the trigger that picked it up puts it down.
        if (!grabbed) break;
      // falls through
      case "confirm":
      case "options":
        onReorder(order);
        draft = null;
        cue("drop");
        break;
      case "back":
        draft = null;
        break;
      case "grab":
        break;
      default:
        cue("bump");
    }
  }

  const count = (shelf: Shelf) =>
    say.shelves.summary(shelf.games.length, shelf.pinned);
</script>

<header>
  <ScreenTitle place="library" name={say.places.shelves} />
  <Hints
    hints={draft
      ? [
          { button: "move", label: say.common.move },
          { button: "confirm", label: say.common.place },
          { button: "back", label: say.common.cancel },
        ]
      : [
          { button: "confirm", label: say.shelves.showHide },
          { button: "options", label: say.common.options },
          { button: "back", label: say.common.back },
        ]}
  />
</header>

<main class="shelves">
  {#if rows.length === 0}
    <p class="empty">{say.shelves.none}</p>
  {/if}
  <ul class="rows" class:led={led.at !== null} style:--first={led.now} bind:this={list}>
    {#each rows as shelf, i (shelf.id)}
      <li class="row" data-spot={shelf.id} class:focused={index === i} class:carried={draft !== null && index === i} animate:flip={glide}>
        <div class="plate"></div>
        <div class="text">
          <span class="name">{shelf.name}</span>
          <span class="description">{count(shelf)}</span>
        </div>
        <Switch on={!shelf.hidden} label={shelf.name} />
      </li>
    {/each}
  </ul>
</main>

<style>
  header {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    z-index: 2;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 5vh var(--edge) 0;
  }

  .shelves {
    position: fixed;
    inset: 0;
    padding: 17vh var(--edge) 0;
    overflow: hidden;
    mask-image: linear-gradient(transparent 14vh, #000 18vh);
  }

  .empty {
    margin: 0;
    color: var(--text-dim);
    font-size: 1.9vh;
  }

  /* The list slides so the focused row stays in view past the fifth row. */
  .rows {
    display: flex;
    flex-direction: column;
    gap: 2.2vh;
    margin: 0;
    padding: 1vh 0;
    list-style: none;
    transform: translateY(calc(var(--first) * -10.2vh));
    transition: transform var(--motion-element) var(--ease-out);
  }

  /* Two fingers take it along: close behind them, and softly to its end. */
  .rows.led {
    transition-duration: var(--motion-micro);
  }

  .row {
    position: relative;
    display: flex;
    align-items: center;
    gap: 2.6vh;
    height: 8vh;
    padding: 0 3vh;
    will-change: transform;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .row.focused {
    z-index: 1;
    transform: scale(1.025);
  }

  .row.carried {
    z-index: 2;
  }

  .plate {
    position: absolute;
    inset: 0;
    background: rgb(255 255 255 / 0.06);
    outline: 0.35vh solid transparent;
    transition: outline-color var(--motion-micro) var(--ease-out);
  }

  .focused .plate {
    outline-color: var(--accent);
  }

  .text {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 0.6vh;
    flex: 1;
    min-width: 0;
  }

  .name {
    font-size: 2.4vh;
    font-weight: 700;
  }

  .description {
    font-size: 1.6vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.75);
  }
</style>
