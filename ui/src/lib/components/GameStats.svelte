<script lang="ts">
  import { played } from "../format";
  import { say } from "../lang";
  import { TROPHY } from "../shapes";
  import type { Achievement, Game } from "../types";

  // Your story with a game in three numbers: the hours in all, those of the
  // last two weeks, and the achievements in a ring that fills with them; with
  // every one, the trophy of a perfect game stands in it.
  interface Props {
    game: Game;
    /** The game's achievements, once read: for a game whose counts are not known. */
    achievements: Achievement[];
  }

  let { game, achievements }: Props = $props();

  const hours = $derived(played(game.playtime ?? 0));
  const recent = $derived(played(game.recent ?? 0));
  const counts = $derived(
    game.achievements ??
      (achievements.length > 0
        ? { unlocked: achievements.filter((a) => a.unlockedAt !== null).length, total: achievements.length }
        : null),
  );

  const RADIUS = 17;
  const AROUND = 2 * Math.PI * RADIUS;
</script>

<div class="stats">
  <div class="stat">
    <b>{hours.value}<em>{hours.unit}</em></b>
    <span>{say.game.played}</span>
  </div>
  <div class="stat">
    <b>{recent.value}<em>{recent.unit}</em></b>
    <span>{say.game.lastWeeks}</span>
  </div>
  {#if counts}
    <div class="stat with-ring">
      <svg viewBox="0 0 40 40" aria-hidden="true">
        <circle class="whole" cx="20" cy="20" r={RADIUS} />
        {#if counts.unlocked > 0}
          <circle
            cx="20"
            cy="20"
            r={RADIUS}
            stroke-dasharray="{(AROUND * counts.unlocked) / counts.total} {AROUND}"
            transform="rotate(-90 20 20)"
          />
        {/if}
        {#if counts.unlocked >= counts.total}
          <path d={TROPHY} transform="translate(20 20.4) scale(0.84) translate(-12 -12)" />
        {/if}
      </svg>
      <div>
        <b>{counts.unlocked}<em>/ {counts.total}</em></b>
        <span>{say.common.achievements}</span>
      </div>
    </div>
  {/if}
</div>

<style>
  .stats {
    display: flex;
    align-items: flex-end;
    gap: 5.3vh;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  b {
    display: block;
    font-size: 5.7vh;
    font-weight: 300;
    line-height: 1;
    white-space: nowrap;
  }

  em {
    margin-left: 0.6vh;
    font-size: 2.5vh;
    font-style: normal;
    font-weight: 500;
  }

  span {
    display: block;
    margin-top: 0.9vh;
    font-size: 1.8vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.65);
    white-space: nowrap;
  }

  .with-ring {
    display: flex;
    align-items: center;
    gap: 1.8vh;
    text-align: left;
  }

  svg {
    width: 7.6vh;
    height: 7.6vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 2;
  }

  .whole {
    opacity: 0.2;
  }

  path {
    fill: var(--text);
    stroke: none;
  }
</style>
