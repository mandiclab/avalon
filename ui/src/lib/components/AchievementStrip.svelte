<script lang="ts" module>
  import type { Achievement } from "../types";

  /** Unlocked first, the latest first; then locked, the most common first (the nearest to reach). */
  export function inOrder(list: Achievement[]): Achievement[] {
    const unlocked = list.filter((a) => a.unlockedAt !== null).sort((a, b) => (b.unlockedAt ?? 0) - (a.unlockedAt ?? 0));
    const locked = list.filter((a) => a.unlockedAt === null).sort((a, b) => (b.rarity ?? -1) - (a.rarity ?? -1));
    return [...unlocked, ...locked];
  }
</script>

<script lang="ts">
  import { imageSources } from "../api";
  import FallbackImage from "./FallbackImage.svelte";

  // A game's achievements beside its Play button: a row of their pictures,
  // unlocked ones in colour, locked ones greyed. While the cursor is in it
  // (`active`) the chosen one stands at the row's start, ringed, and above the
  // row it says what it is, when it was unlocked and how rare it is (the page
  // makes room for it). At most eight show at once, clear of the hints.
  interface Props {
    /** Already in order (inOrder). */
    list: Achievement[];
    at: number;
    active: boolean;
  }

  let { list, at, active }: Props = $props();

  const chosen = $derived(active ? list[at] : undefined);
  const secret = $derived(!!chosen && chosen.hidden && chosen.unlockedAt === null);

  function meta(a: Achievement): string {
    const parts = [
      a.unlockedAt === null
        ? "Locked"
        : a.unlockedAt > 0
          ? `Unlocked ${new Date(a.unlockedAt * 1000).toLocaleDateString("en-US", { month: "short", day: "numeric", year: "numeric" })}`
          : "Unlocked",
    ];
    if (a.rarity !== null) parts.push(`${a.rarity < 10 ? a.rarity.toFixed(1) : Math.round(a.rarity)}% of players`);
    return parts.join(" · ");
  }
</script>

<div class="strip">
  <div class="about">
    {#if chosen}
      <span class="name">{secret ? "Hidden achievement" : chosen.name}</span>
      <span class="description">{secret ? "Keep playing to find it" : chosen.description}</span>
      <span class="meta">{meta(chosen)}</span>
    {/if}
  </div>
  <div class="window">
    <ul class="track" style:--at={active ? at : 0}>
      {#each list as achievement, i (achievement.id)}
        {@const locked = achievement.unlockedAt === null}
        <li class="badge" class:locked class:focused={active && i === at}>
          <FallbackImage
            sources={imageSources([locked ? achievement.iconLocked : achievement.icon, achievement.icon].filter((image) => image !== null))}
            alt=""
          />
        </li>
      {/each}
    </ul>
  </div>
</div>

<style>
  .strip {
    --badge: 7.6vh;
    --badge-gap: 1.4vh;
    position: relative;
    flex: 1;
    min-width: 0;
    max-width: calc(8 * (var(--badge) + var(--badge-gap)));
    align-self: stretch;
  }

  /* Above the row, from its start: what the chosen one is, or how many there are. */
  .about {
    position: absolute;
    left: 0;
    right: 0;
    bottom: calc(100% + 1.8vh);
    display: flex;
    flex-direction: column;
    gap: 0.6vh;
    max-width: 70vh;
  }

  .name {
    font-size: 2.3vh;
    font-weight: 700;
  }

  .description {
    font-size: 1.8vh;
    font-weight: 500;
    line-height: 1.35;
  }

  .meta {
    font-size: 1.7vh;
    font-weight: 600;
    color: var(--text-dim);
  }

  /* Room around the row for the chosen badge to grow; it fades out toward the right edge. */
  .window {
    margin: -1.2vh 0 -1.2vh -1.2vh;
    padding: 1.2vh;
    overflow: hidden;
    mask-image: linear-gradient(to right, #000 75%, transparent);
  }

  .track {
    display: flex;
    gap: var(--badge-gap);
    margin: 0;
    padding: 0;
    list-style: none;
    transform: translateX(calc(var(--at) * -1 * (var(--badge) + var(--badge-gap))));
    transition: transform var(--motion-element) var(--ease-out);
  }

  .badge {
    position: relative;
    flex: none;
    width: var(--badge);
    height: var(--badge);
    background: rgb(255 255 255 / 0.06);
    outline: 0.35vh solid transparent;
    will-change: transform;
    transition:
      transform var(--motion-element) var(--ease-out),
      outline-color var(--motion-micro) var(--ease-out),
      opacity var(--motion-micro) var(--ease-out);
  }

  .badge :global(img) {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .badge.locked {
    opacity: 0.55;
  }

  .badge.focused {
    z-index: 1;
    opacity: 1;
    outline-color: var(--accent);
    transform: scale(1.09);
  }
</style>
