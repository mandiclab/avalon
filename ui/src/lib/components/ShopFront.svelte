<script lang="ts">
  // The shop of the Store (PlaceIcon). Chosen, it opens: its shutter rolls up
  // under the awning, and there stands a game, 2:3 like every cover. When the
  // cursor leaves, the shutter comes down again.
  // Lines only, so nothing can hide behind anything: what the shutter covers is
  // left out of the drawing, worked out for every frame.
  import { untrack } from "svelte";
  import { Tween } from "svelte/motion";
  import { living } from "../motion";

  let { active }: { active: boolean } = $props();

  /** The awning's edge, and the floor. */
  const TOP = 9.5;
  const FLOOR = 20.5;
  /** The shutter's slats. */
  const SLATS = [0, 1, 2].map((i) => FLOOR - (i * (FLOOR - TOP)) / 3);
  const GAME_TOP = 13.9;

  const up = new Tween(untrack(() => (active ? 1 : 0)));
  $effect(() => void up.set(active ? 1 : 0, active ? living.show : living.rest));

  const raised = $derived(up.current * (FLOOR - TOP));
  const shutter = $derived(
    SLATS.map((y) => y - raised)
      .filter((y) => y > TOP)
      .map((y) => `M4.5 ${y.toFixed(3)}h15`)
      .join(""),
  );
  const game = $derived.by(() => {
    const from = Math.max(FLOOR - raised, GAME_TOP);
    const sides = `M9.8 ${FLOOR}V${from.toFixed(3)}`;
    return from > GAME_TOP ? `${sides}M14.2 ${FLOOR}V${from.toFixed(3)}` : `${sides}H14.2V${FLOOR}`;
  });
</script>

<path d="M5.5 3.5h13l3 6h-19zM8.8 9.5l1-6M15.2 9.5l-1-6M4.5 9.5v11h15v-11" />
<path d={shutter + game} />
