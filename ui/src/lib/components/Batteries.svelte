<script lang="ts">
  import { isLow } from "../batteries.svelte";
  import type { Charge } from "../input";
  import { say } from "../lang";
  import { PAD_BODY } from "./PadPicture.svelte";

  // How full the controllers are: each one drawn, beside it its battery and the
  // percent. One that does not tell has a plug when it is on a cable, else a
  // question mark. More of them than fit go without the battery's own picture.
  let { batteries }: { batteries: Charge[] } = $props();

  const MANY = 4;
</script>

<ul class:many={batteries.length >= MANY}>
  {#each batteries as { id, name, family, percent, charging, wired } (id)}
    <li class:low={isLow({ percent, charging })} aria-label={percent === null ? say.controllers.batteryUnknown(name) : say.controllers.battery(name, percent, charging)}>
      <svg class="pad" viewBox="0 0 160 104" aria-hidden="true">
        <path d={PAD_BODY[family === "playstation" ? "playstation" : "xbox"]} />
        {#if family === "playstation"}
          <path d="M56 11l4 23h40l4-23" /><circle cx="60" cy="53" r="8" /><circle cx="100" cy="53" r="8" />
        {:else}
          <circle cx="50" cy="31" r="8" /><circle cx="97" cy="52" r="8" /><path d="M64 44v16M56 52h16" /><circle cx="111" cy="31" r="8" />
        {/if}
      </svg>
      {#if percent !== null}
        <svg class="battery" viewBox="0 0 28 14" aria-hidden="true">
          <path d="M1 1h23v12H1zM24.5 5h2.5v4h-2.5" />
          <rect x="3" y="3" width={(19 * percent) / 100} height="8" />
        </svg>
        {#if charging}<svg class="bolt" viewBox="0 0 8 14" aria-hidden="true"><path d="M5 0L0.5 8H4L3 14l4.5-8H4z" /></svg>{/if}
        {percent}%
      {:else if wired}
        <svg class="plug" viewBox="0 0 24 24" aria-hidden="true"><path d="M8 2v6M16 2v6M5 8h14v3l-3.5 5h-7L5 11zM12 16v6" /></svg>
      {:else}
        ?
      {/if}
    </li>
  {/each}
</ul>

<style>
  /* Beside the clock over a game there is not room for all in one row. */
  ul {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 1vh 2vh;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: 0.8vh;
    font-size: 1.8vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  svg {
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-linejoin: round;
  }

  .pad {
    width: 3.9vh;
    height: 2.55vh;
    stroke-width: 6.5;
  }

  circle {
    fill: currentColor;
    stroke: none;
  }

  .battery {
    width: 3vh;
    height: 1.5vh;
    stroke-width: 1.7;
    stroke-linejoin: miter;
  }

  .many {
    column-gap: 1.6vh;
  }

  .many .battery {
    display: none;
  }

  rect {
    fill: currentColor;
    stroke: none;
  }

  .low rect {
    fill: #ff5c4d;
  }

  /* With no battery drawn, the percent is what turns red. */
  .many .low {
    color: #ff8a7d;
  }

  .bolt {
    width: 1vh;
    height: 1.8vh;
    margin: 0 -0.3vh;
    fill: currentColor;
    stroke: none;
  }

  .plug {
    width: 2vh;
    height: 2vh;
    stroke-width: 2;
  }
</style>
