<script lang="ts">
  // The sign of Media (PlaceIcon): a play sign in a circle, for films and music
  // alike. Chosen, the circle runs out clockwise from its top and is drawn anew
  // the same way, once, as a line that shows how far something has played. Left
  // meanwhile, it goes on to whichever end is nearer: both look the same.
  import { untrack } from "svelte";
  import { cubicInOut } from "svelte/easing";
  import { Tween } from "svelte/motion";
  import { living } from "../motion";

  let { active }: { active: boolean } = $props();

  const ROUND_MS = 1500;
  /** What stays of the circle where it is not drawn yet. */
  const FAINT = 0.3;
  const FADES = 0.25;

  /** 0 to 1 it runs out, from there to 2 it is drawn. */
  const round = new Tween(0);
  $effect(() => {
    const at = untrack(() => round.current);
    const to = active || at > 1 ? 2 : 0;
    round.set(to, active ? { duration: ROUND_MS * (1 - at / 2), easing: cubicInOut, delay: at === 0 ? 80 : 0 } : living.rest).then(() => {
      if (round.current === 2 && round.target === 2 && !active) round.set(0, { duration: 0 });
    });
  });

  const drawn = $derived(round.current < 1 ? 1 - round.current : round.current - 1);
  const start = $derived(round.current < 1 ? round.current : 0);
  const whole = $derived(1 - (1 - FAINT) * Math.min(1, round.current / FADES, (2 - round.current) / FADES));
</script>

<circle cx="12" cy="12" r="8.75" opacity={whole} />
{#if whole < 1}
  <path pathLength="1" d="M12 3.25a8.75 8.75 0 0 1 0 17.5a8.75 8.75 0 0 1 0-17.5" stroke-dasharray="0 {start} {drawn} 1" />
{/if}
<path d="M9.9 8.1v7.8l6.3-3.9z" />
