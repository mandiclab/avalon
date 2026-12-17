<script lang="ts">
  import { untrack, type Snippet } from "svelte";

  // A long list of rows, one of them chosen: songs, episodes. Only those near
  // the chosen one are there at all, so a thousand are as quick as ten.
  interface Props {
    count: number;
    at: number;
    /** How high a row is, with the gap under it, and how many are seen at once. */
    rowVh: number;
    seen: number;
    row: Snippet<[number]>;
  }

  let { count, at, rowVh, seen, row }: Props = $props();

  const last = $derived(Math.max(count - seen, 0));
  let first = $state(untrack(() => Math.min(Math.max(at - Math.floor(seen / 2), 0), last)));
  // It moves only as far as it must to keep the chosen one and its neighbours in view.
  $effect.pre(() => {
    const [down, up] = [at - seen + 2, at - 1];
    first = Math.min(Math.max(Math.min(untrack(() => first), up), down, 0), last);
  });

  const SPARE = 8;
  const from = $derived(Math.max(Math.floor(first) - SPARE, 0));
  const there = $derived(Array.from({ length: Math.min(Math.ceil(seen) + SPARE * 2, count - from) }, (_, i) => from + i));
</script>

<div class="window" style:height="{seen * rowVh}vh">
  <ul style:transform="translateY({-first * rowVh}vh)">
    {#each there as i (i)}
      <li style:top="{i * rowVh}vh" style:height="{rowVh}vh">{@render row(i)}</li>
    {/each}
  </ul>
</div>

<style>
  .window {
    position: relative;
    /* Room around the chosen row, which grows a little; below, its own gap is enough. */
    margin: -1vh -2vh 0;
    padding: 1vh 2vh 0;
    box-sizing: content-box;
    overflow: hidden;
  }

  ul {
    position: relative;
    margin: 0;
    padding: 0;
    list-style: none;
    will-change: transform;
    transition: transform var(--motion-element) var(--ease-out);
  }

  li {
    position: absolute;
    left: 0;
    right: 0;
  }
</style>
