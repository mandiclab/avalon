<script lang="ts">
  import { isLow } from "../batteries.svelte";
  import type { Charge } from "../input";
  import { say } from "../lang";

  // How full the controllers are: a small battery for each, and its percent.
  let { batteries }: { batteries: Charge[] } = $props();
</script>

<ul>
  {#each batteries as { id, name, percent, charging } (id)}
    <li class:low={isLow({ percent, charging })} aria-label={say.controllers.battery(name, percent, charging)}>
      <svg viewBox="0 0 28 14" aria-hidden="true">
        <path d="M1 1h23v12H1zM24.5 5h2.5v4h-2.5" />
        <rect x="3" y="3" width={(19 * percent) / 100} height="8" />
      </svg>
      {#if charging}<svg class="bolt" viewBox="0 0 8 14" aria-hidden="true"><path d="M5 0L0.5 8H4L3 14l4.5-8H4z" /></svg>{/if}
      {percent}%
    </li>
  {/each}
</ul>

<style>
  ul {
    display: flex;
    gap: 2vh;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: 0.9vh;
    font-size: 1.8vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  svg {
    width: 3.6vh;
    height: 1.8vh;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
  }

  rect {
    fill: currentColor;
    stroke: none;
  }

  .low rect {
    fill: #ff5c4d;
  }

  .bolt {
    width: 1vh;
    margin: 0 -0.3vh;
    fill: currentColor;
    stroke: none;
  }
</style>
