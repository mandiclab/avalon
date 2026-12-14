<script lang="ts" module>
  import type { Achievement } from "../types";

  /** How the achievements are put in order. */
  export const SORTS = ["recent", "rare", "common", "name"] as const;
  export type Sort = (typeof SORTS)[number];
  export const SORT_NAMES: Record<Sort, string> = {
    recent: "Newest",
    rare: "Rarest",
    common: "Most common",
    name: "A to Z",
  };

  /** Unlocked first, then locked, each in the chosen order (locked ones by
      "Newest" go most common first: the nearest to reach). */
  export function sorted(list: Achievement[], sort: Sort): { unlocked: Achievement[]; locked: Achievement[] } {
    const rarity = (a: Achievement) => a.rarity ?? 101;
    const by: Record<Sort, (a: Achievement, b: Achievement) => number> = {
      recent: (a, b) => (b.unlockedAt ?? 0) - (a.unlockedAt ?? 0) || rarity(b) - rarity(a),
      rare: (a, b) => rarity(a) - rarity(b),
      common: (a, b) => rarity(b) - rarity(a),
      name: (a, b) => a.name.localeCompare(b.name),
    };
    const order = by[sort];
    const lockedOrder = sort === "recent" ? by.common : order;
    return {
      unlocked: list.filter((a) => a.unlockedAt !== null).sort(order),
      locked: list.filter((a) => a.unlockedAt === null).sort(lockedOrder),
    };
  }
</script>

<script lang="ts">
  import { imageSources } from "../api";
  import FallbackImage from "./FallbackImage.svelte";
  import type { Game, GameDetails } from "../types";

  // The lower part of a game's page, under its Play button: what the game is
  // (its description, who made it) on the left, and on the right every
  // achievement, unlocked ones first, then the locked; the order can be
  // changed (`sort`). While the cursor is in the list (`active`) the chosen
  // row (`at`, counted over both groups) is ringed and kept in view.
  interface Props {
    game: Game;
    details: GameDetails | null;
    achievements: Achievement[];
    sort: Sort;
    at: number;
    active: boolean;
  }

  let { game, details, achievements, sort, at, active }: Props = $props();

  const groups = $derived(sorted(achievements, sort));
  const hours = $derived.by(() => {
    const minutes = game.playtime ?? 0;
    return minutes < 60 ? `${minutes} min played` : `${Math.round(minutes / 60).toLocaleString("en-US")} h played`;
  });
  const paragraphs = $derived(details?.description?.split("\n\n") ?? []);

  // The list slides so the chosen row stays in view, a little below the top.
  let list = $state<HTMLElement>();
  let shift = $state(0);
  $effect(() => {
    void sort;
    const row = list?.querySelectorAll<HTMLElement>(".row")[at];
    if (!list || !row) return;
    const room = list.parentElement?.clientHeight ?? 0;
    shift = Math.max(0, Math.min(row.offsetTop - room * 0.3, list.scrollHeight - room));
  });

  function when(a: Achievement): string {
    if (a.unlockedAt === null) return "Locked";
    if (a.unlockedAt === 0) return "Unlocked";
    return new Date(a.unlockedAt * 1000).toLocaleDateString("en-US", { month: "short", day: "numeric", year: "numeric" });
  }

  function share(a: Achievement): string | null {
    if (a.rarity === null) return null;
    return `${a.rarity < 10 ? a.rarity.toFixed(1) : Math.round(a.rarity)}% of players`;
  }
</script>

{#snippet row(a: Achievement, index: number)}
  {@const locked = a.unlockedAt === null}
  {@const secret = locked && a.hidden}
  <li class="row" class:locked class:focused={active && index === at}>
    <div class="plate"></div>
    <div class="badge">
      <FallbackImage sources={imageSources([locked ? a.iconLocked : a.icon, a.icon].filter((image) => image !== null))} alt="" />
    </div>
    <div class="text">
      <span class="name">{secret ? "Hidden achievement" : a.name}</span>
      <span class="description">{secret ? "Keep playing to find it" : a.description}</span>
    </div>
    <div class="facts">
      <span class="when">{when(a)}</span>
      {#if share(a)}<span class="share">{share(a)}</span>{/if}
    </div>
  </li>
{/snippet}

<div class="details">
  <section class="about">
    <h1>{game.title}</h1>
    <p class="meta">
      {#if details?.developers.length}<span>{details.developers.join(", ")}</span>{/if}
      {#if details?.publishers.length && details.publishers.join() !== details.developers.join()}
        <span>{details.publishers.join(", ")}</span>
      {/if}
      <span>{hours}</span>
    </p>
    {#if paragraphs.length > 0}
      <div class="description-text">
        {#each paragraphs as paragraph, i (i)}<p>{paragraph}</p>{/each}
      </div>
    {:else}
      <p class="quiet">No description on this computer yet.</p>
    {/if}
  </section>

  <section class="achievements">
    <header>
      <h2>Achievements</h2>
      {#if achievements.length > 0}
        <span class="count">{groups.unlocked.length} / {achievements.length}</span>
      {/if}
    </header>
    {#if achievements.length === 0}
      <p class="quiet">This game has no achievements.</p>
    {:else}
      <div class="window">
        <ul class="list" bind:this={list} style:transform="translateY({-shift}px)">
          {#if groups.unlocked.length > 0}
            <li class="group">Unlocked · {groups.unlocked.length}</li>
            {#each groups.unlocked as a, i (a.id)}{@render row(a, i)}{/each}
          {/if}
          {#if groups.locked.length > 0}
            <li class="group">Locked · {groups.locked.length}</li>
            {#each groups.locked as a, i (a.id)}{@render row(a, groups.unlocked.length + i)}{/each}
          {/if}
        </ul>
      </div>
    {/if}
  </section>
</div>

<style>
  .details {
    position: absolute;
    inset: 0;
    display: flex;
    gap: 6vh;
    /* Clear of the top bar above and the hints below. */
    padding: 15vh var(--edge) 12vh;
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
  }

  .about {
    display: flex;
    flex-direction: column;
    gap: 1.6vh;
    flex: none;
    width: 58vh;
    min-height: 0;
  }

  h1 {
    margin: 0;
    font-size: 4vh;
    font-weight: 700;
    line-height: 1.1;
  }

  .meta {
    display: flex;
    flex-wrap: wrap;
    gap: 0.6vh 2.4vh;
    margin: 0 0 1vh;
    font-size: 1.8vh;
    font-weight: 600;
    color: var(--text-dim);
  }

  /* As much of the description as fits, fading out at its foot. */
  .description-text {
    flex: 1;
    min-height: 0;
    overflow: hidden;
    mask-image: linear-gradient(#000 75%, transparent);
  }

  .description-text p {
    margin: 0 0 1.4vh;
    font-size: 1.9vh;
    font-weight: 500;
    line-height: 1.55;
  }

  .quiet {
    margin: 0;
    font-size: 1.9vh;
    font-weight: 500;
    color: var(--text-dim);
  }

  .achievements {
    display: flex;
    flex-direction: column;
    gap: 1.6vh;
    flex: 1;
    min-width: 0;
    min-height: 0;
  }

  header {
    display: flex;
    align-items: baseline;
    gap: 2vh;
  }

  h2 {
    margin: 0;
    font-size: 3vh;
    font-weight: 700;
  }

  .count {
    font-size: 2.2vh;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }

  /* The rows scroll inside, fading at the top and foot; room around for the chosen one to grow. */
  .window {
    flex: 1;
    min-height: 0;
    margin: 0 -1.5vh;
    padding: 0 1.5vh;
    overflow: hidden;
    mask-image: linear-gradient(transparent, #000 3vh, #000 calc(100% - 5vh), transparent);
  }

  .list {
    display: flex;
    flex-direction: column;
    gap: 1.2vh;
    margin: 0;
    padding: 2vh 0;
    list-style: none;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .group {
    margin-top: 1.6vh;
    font-size: 1.7vh;
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--text-dim);
  }

  .row {
    position: relative;
    display: flex;
    align-items: center;
    gap: 2.2vh;
    flex: none;
    height: 9vh;
    padding: 0 2.2vh 0 1.2vh;
    will-change: transform;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .row.focused {
    z-index: 1;
    transform: scale(1.02);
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

  .badge {
    position: relative;
    flex: none;
    width: 6.6vh;
    height: 6.6vh;
    overflow: hidden;
    background: rgb(255 255 255 / 0.08);
  }

  .locked .badge,
  .locked .text {
    opacity: 0.6;
  }

  .text {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 0.5vh;
    flex: 1;
    min-width: 0;
  }

  .name {
    font-size: 2.1vh;
    font-weight: 700;
  }

  .description {
    overflow: hidden;
    font-size: 1.6vh;
    font-weight: 500;
    white-space: nowrap;
    text-overflow: ellipsis;
    color: rgb(244 244 245 / 0.75);
  }

  .facts {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 0.5vh;
    flex: none;
    font-size: 1.6vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .share {
    color: var(--text-dim);
  }
</style>
