<script lang="ts" generics="T">
  import { untrack, type Snippet } from "svelte";
  import { Led } from "../pointer.svelte";

  // A row of things the cursor goes through sideways. It reaches across the
  // whole screen and slides only as far as it must to keep the chosen one in
  // view with its neighbours, so a short row never moves.
  interface Props {
    items: T[];
    key: (item: T) => string;
    /** The chosen one. */
    at: number;
    item: Snippet<[T, number]>;
  }

  let { items, key, at, item }: Props = $props();

  let track: HTMLElement;
  let shift = $state(0);
  let end = $state(0);
  /** Two fingers take it anywhere. */
  export const led = new Led(() => shift, () => end);

  $effect(() => {
    void items;
    const chosen = track.children[at] as HTMLElement | undefined;
    if (!chosen) return;
    const room = track.clientWidth;
    const beside = chosen.offsetWidth * 1.5;
    const last = track.lastElementChild as HTMLElement;
    end = Math.max(0, last.offsetLeft + last.offsetWidth - room);
    const from = untrack(() => (led.at === null ? shift : led.now));
    const back = chosen.offsetLeft - beside;
    const on = chosen.offsetLeft + chosen.offsetWidth + beside - room;
    shift = Math.min(Math.max(Math.min(from, back), on, 0), end);
  });
</script>

<ul bind:this={track} class:led={led.at !== null} style:transform="translateX({-led.now}px)">
  {#each items as entry, i (key(entry))}
    <li>{@render item(entry, i)}</li>
  {/each}
</ul>

<style>
  ul {
    position: relative;
    display: flex;
    gap: var(--strip-gap, 1.1vh);
    margin: 0;
    padding: 0;
    list-style: none;
    will-change: transform;
    transition: transform var(--motion-element) var(--ease-out);
  }

  /* Two fingers take it along: close behind them, and softly to its end. */
  ul.led {
    transition-duration: var(--motion-micro);
  }

  li {
    flex: none;
  }
</style>
