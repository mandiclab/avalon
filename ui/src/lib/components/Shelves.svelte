<script lang="ts">
  // The four squares of the Library (PlaceIcon). Chosen, the upper two change
  // places, one lifted over the other, like a game moved on a shelf; then the
  // two below. Left while they are at it, each pair goes on to whichever end is
  // nearer: both look the same, so nothing has to be put back.
  import { untrack } from "svelte";
  import { cubicInOut, linear, sineInOut } from "svelte/easing";
  import { Tween } from "svelte/motion";
  import { living } from "../motion";

  let { active }: { active: boolean } = $props();

  const SWAP_MS = 900;
  const STEP = 10;
  const LIFT = 2;
  /** The part of the way it is being lifted, and put down again. */
  const LIFTING = 0.25;

  const pairs = [
    { y: 3.5, delay: 150, swap: new Tween(0) },
    { y: 13.5, delay: 450, swap: new Tween(0) },
  ];

  $effect(() => {
    const on = active;
    for (const { swap, delay } of pairs) {
      const at = untrack(() => swap.current);
      const to = on || at > 0.5 ? 1 : 0;
      const timing = !on
        ? living.rest
        : { duration: SWAP_MS * (1 - at), easing: linear, delay: at === 0 ? delay : 0 };
      swap.set(to, timing).then(() => {
        // Changed places, they are as they were at first.
        if (swap.current === 1 && swap.target === 1 && !active) swap.set(0, { duration: 0 });
      });
    }
  });

  const across = (at: number) => STEP * cubicInOut(at);
  const lifted = (at: number) => LIFT * sineInOut(Math.min(1, at / LIFTING, (1 - at) / LIFTING));
</script>

{#each pairs as { y, swap } (y)}
  <rect x={13.5 - across(swap.current)} {y} width="7" height="7" />
  <rect x={3.5 + across(swap.current)} y={y - lifted(swap.current)} width="7" height="7" />
{/each}
