<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { SHOW_NAMES, SHOWS, SORT_NAMES, SORTS, sortsFor, type Show, type Sort } from "../achievements";
  import { cue } from "../audio";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { duration } from "../motion";
  import { takeSpots } from "../pointer.svelte";

  // The small menu under a game's achievements: which of them to show and in
  // what order, side by side. Up and down go through a column, left and right
  // between the two; A picks, and the row above follows at once, so the menu
  // stays until B or the options button closes it.
  interface Props {
    show: Show;
    sort: Sort;
    /** How many achievements each choice has; one with none cannot be picked. */
    counts: Record<Show, number>;
    onShow: (show: Show) => void;
    onSort: (sort: Sort) => void;
    onClose: () => void;
  }

  let { show, sort, counts, onShow, onSort, onClose }: Props = $props();

  let column = $state<"show" | "sort">("show");
  // Each column opens on what is picked in it.
  // svelte-ignore state_referenced_locally
  const at = $state({ show: SHOWS.indexOf(show), sort: SORTS.indexOf(sort) });
  const length = $derived((column === "show" ? SHOWS : SORTS).length);
  const canShow = (each: Show) => counts[each] > 0;
  const canSort = (each: Sort) => sortsFor(show).includes(each);

  // Subscribed last, so the page underneath gets nothing while it is open.
  let root: HTMLElement;
  $effect(() => {
    const stops = [
      onAction(handle),
      takeSpots({
        root: () => root,
        here: () => `${column} ${at[column]}`,
        choose: (spot) => {
          const [to, index] = spot.split(" ") as ["show" | "sort", string];
          column = to;
          at[to] = Number(index);
        },
      }),
    ];
    return () => stops.reverse().forEach((stop) => stop());
  });

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = at[column] + (action === "up" ? -1 : 1);
        if (next < 0 || next >= length) return cue("bump");
        at[column] = next;
        break;
      }
      case "left":
      case "right": {
        const next = action === "left" ? "show" : "sort";
        if (next === column) return cue("bump");
        column = next;
        // Coming over, the cursor lands on what is picked there.
        at[next] = next === "show" ? SHOWS.indexOf(show) : SORTS.indexOf(sort);
        break;
      }
      case "confirm":
        if (column === "show") {
          const picked = SHOWS[at.show];
          if (picked === show || !canShow(picked)) return cue("bump");
          onShow(picked);
        } else {
          const picked = SORTS[at.sort];
          if (picked === sort || !canSort(picked)) return cue("bump");
          onSort(picked);
        }
        cue("toggleOn");
        break;
      case "back":
      case "options":
        cue("menuClose");
        onClose();
        break;
      default:
        cue("bump");
    }
  }
</script>

{#snippet choice(spot: string, name: string, count: number | null, picked: boolean, focused: boolean, possible: boolean)}
  <div class="choice" data-spot={spot} role="menuitemradio" aria-checked={picked} aria-disabled={!possible} tabindex="-1" class:picked class:focused class:none={!possible}>
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>
    {name}
    {#if count !== null}<span>{count}</span>{/if}
  </div>
{/snippet}

<div class="menu" bind:this={root} role="menu" aria-label={say.common.achievements} transition:fade={{ duration: duration.element, easing: cubicOut }}>
  <section>
    <h3>{say.common.show}</h3>
    {#each SHOWS as each, i (each)}
      {@render choice(`show ${i}`, SHOW_NAMES[each], counts[each], each === show, column === "show" && i === at.show, canShow(each))}
    {/each}
  </section>
  <section>
    <h3>{say.common.sortBy}</h3>
    {#each SORTS as each, i (each)}
      {@render choice(`sort ${i}`, SORT_NAMES[each], null, each === sort, column === "sort" && i === at.sort, canSort(each))}
    {/each}
  </section>
</div>

<style>
  .menu {
    display: flex;
    gap: 3vh;
  }

  section {
    display: flex;
    flex-direction: column;
    gap: 0.9vh;
    width: 38vh;
  }

  h3 {
    margin: 0 0 0.4vh;
    font-size: 1.8vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.65);
  }

  .choice {
    display: flex;
    align-items: center;
    gap: 1.4vh;
    height: 5.6vh;
    padding: 0 2vh 0 1.6vh;
    font-size: 2vh;
    font-weight: 600;
    background: rgb(255 255 255 / 0.07);
    outline: 0.35vh solid transparent;
    transition: outline-color var(--motion-micro) var(--ease-out);
  }

  .focused {
    outline-color: var(--accent);
  }

  .none {
    color: rgb(244 244 245 / 0.4);
  }

  span {
    margin-left: auto;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    opacity: 0.65;
  }

  /* The tick stands only by what is picked; its room is always there. */
  svg {
    flex: none;
    width: 2.2vh;
    height: 2.2vh;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.6;
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .picked svg {
    opacity: 1;
  }
</style>
