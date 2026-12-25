<script lang="ts">
  import { say } from "../lib/lang";
  import { lasting } from "../lib/format";
  import type { Seen } from "../lib/phoneTalk";
  import Icon from "./Icon.svelte";
  import { tell, tv, tvNow } from "./line.svelte";
  import Picture from "./Picture.svelte";

  // A game is played: how long already, how full the controllers are, its
  // manual, and what avalon's menu over it has.
  let { seen, game }: { seen: Seen; game: NonNullable<Seen["game"]> } = $props();

  let now = $state(tvNow());
  $effect(() => {
    const timer = setInterval(() => (now = tvNow()), 10_000);
    return () => clearInterval(timer);
  });

  const since = $derived(new Date(game.since).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }));
  const pads = $derived(
    seen.pads.map(({ key, name, percent, charging, wired }) => ({ key, name: seen.whose?.[key]?.name ?? name, colour: seen.whose?.[key]?.colour ?? "#fff", percent, charging, wired })),
  );

  let opening = $state(false);
  $effect(() => {
    if (tv.manual || tv.failed) opening = false;
  });

  /** Quit was pressed once: for a moment it asks. */
  let sure = $state(false);
  const ASKS_MS = 4000;
  $effect(() => {
    if (!sure) return;
    const gone = setTimeout(() => (sure = false), ASKS_MS);
    return () => clearTimeout(gone);
  });

  function quit() {
    if (!sure) return void (sure = true);
    sure = false;
    tell({ do: "quit" });
  }
</script>

<div class="art">
  <Picture src={game.is?.art} class="picture" />
  {#if game.is?.logo}<Picture src={game.is.logo} class="logo" />{:else}<h1>{game.is?.title}</h1>{/if}
</div>

<div class="time">
  <b>{game.since ? lasting((now - game.since) / 1000) : ""}</b>
  <span>{game.paused ? say.overlay.paused : game.since ? say.phone.since(since) : ""}</span>
</div>

<div class="rows">
  {#each pads as { key, name, colour, percent, charging } (key)}
    <div class="row pad" style:--own={colour}>
      <Icon name="along" />
      <span>{name}</span>
      <span class="is">{percent === null ? "" : `${percent}%`}</span>
      {#if percent !== null}
        <svg class="battery" viewBox="0 0 30 14" aria-hidden="true">
          <path d="M1 1h28v12H1z" /><rect x="3.500" y="3.500" width={(23 * percent) / 100} height="7" />
          {#if charging}<path class="bolt" d="M16 0L11 8h4l-1 6 5-8h-4z" />{/if}
        </svg>
      {/if}
    </div>
  {/each}
  {#if game.manual}
    <button
      class="row"
      onclick={() => {
        opening = true;
        tell({ do: "manual" });
      }}><Icon name="manual" /><span>{say.phone.manual}</span><span class="is">{opening ? say.phone.opening : say.phone.opensHere}</span></button
    >
  {/if}
</div>

<div class="keys">
  {#if game.mayPause}
    <button class="key full" onclick={() => tell({ do: "pause", on: !game.paused })}>{game.paused ? say.overlay.resume : say.overlay.pause}</button>
  {/if}
  <button class="key" onclick={quit}>{sure ? say.phone.sure : say.game.quit}</button>
</div>

<style>
  .art {
    position: relative;
    flex: 1 1 0;
    min-height: 6rem;
    max-height: 62vw;
    margin: 0 calc(-1 * var(--edge));
  }

  .art :global(.picture) {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 70% 30%;
    mask-image: linear-gradient(#000 60%, transparent);
    -webkit-mask-image: linear-gradient(#000 60%, transparent);
  }

  .art :global(.logo) {
    position: absolute;
    left: var(--edge);
    bottom: 0.6rem;
    max-width: 48%;
    max-height: 5.5rem;
  }

  h1 {
    position: absolute;
    left: var(--edge);
    right: var(--edge);
    bottom: 0.6rem;
    font-size: 1.6rem;
    font-weight: 700;
  }

  .time {
    display: flex;
    flex: none;
    align-items: baseline;
    justify-content: space-between;
    min-height: 3rem;
  }

  b {
    font-size: 2.5rem;
    font-weight: 250;
    letter-spacing: -0.01em;
  }

  .time span {
    color: var(--dim);
    font-weight: 500;
  }

  .rows {
    display: flex;
    flex: 0 1 auto;
    flex-direction: column;
    gap: 0.6rem;
    min-height: 0;
    margin-bottom: auto;
    overflow-y: auto;
  }

  .pad :global(svg) {
    color: var(--own);
  }

  .battery {
    order: 1;
    width: 2.2rem;
    height: 1.05rem;
  }

  .pad .is {
    order: 2;
    flex: none;
    width: 3rem;
  }

  .pad > span:not(.is) {
    flex: 1;
  }

  .battery path {
    stroke-width: 1.5;
  }

  .battery rect {
    fill: currentColor;
    stroke: none;
  }

  .battery .bolt {
    fill: #fff;
    stroke: #12151f;
    stroke-width: 1;
  }
</style>
