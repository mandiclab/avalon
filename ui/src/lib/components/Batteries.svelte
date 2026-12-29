<script lang="ts">
  import { isLow, realPads } from "../batteries.svelte";
  import { tint } from "../cursors.svelte";
  import type { Charge } from "../input";
  import { say } from "../lang";
  import { settings } from "../settings.svelte";
  import PadSign from "./PadSign.svelte";

  // How full the controllers are: each is its own battery, in the colour its
  // cursor has, and red when it is time to plug it in. The percent stands beside
  // it for whoever wants it (Settings > Controls).
  let { batteries: all }: { batteries: Charge[] } = $props();
  const batteries = $derived(realPads(all));
</script>

<ul>
  {#each batteries as { id, name, family, model, percent, charging } (id)}
    {@const low = isLow({ percent, charging })}
    <li class:low aria-label={percent === null ? say.controllers.batteryUnknown(name) : say.controllers.battery(name, percent, charging)}>
      <span style:color={low ? null : tint(id)}><PadSign kind={model ?? family} {percent} {charging} /></span>
      {#if settings.padPercent && percent !== null}<small>{percent}%</small>{/if}
    </li>
  {/each}
</ul>

<style>
  ul {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 1vh 1.4vh;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    --pad: 5vh;
    display: flex;
    align-items: center;
    gap: 0.7vh;
  }

  span {
    display: flex;
  }

  small {
    font-size: 1.8vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .low {
    color: #ff5c4d;
  }
</style>
