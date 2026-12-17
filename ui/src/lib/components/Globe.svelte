<script lang="ts">
  // The globe of the Browser (PlaceIcon). Chosen, it turns half a turn, as if
  // given a push, and comes to rest looking just as it did.
  // Its meridians are worked out for every frame, where they would be on a
  // real globe: squeezed by a transform, their lines would get thinner.
  import { cubicInOut } from "svelte/easing";
  import { Tween } from "svelte/motion";

  let { active }: { active: boolean } = $props();

  const RADIUS = 9;
  /** Degrees between two meridians. One is always on the edge at rest, so a turn by any number of them ends as it began. */
  const APART = 60;
  const TURN = 180;
  const TURN_MS = 1900;
  // The push comes early, the coming to rest is long.
  const pushed = (t: number) => cubicInOut(t ** 0.62);

  const turn = new Tween(0, { duration: TURN_MS, easing: pushed });
  let turning = false;
  $effect(() => {
    // It always comes to rest by itself, also when the cursor has gone on.
    if (!active || turning) return;
    turning = true;
    turn.set(turn.target + TURN).then(() => (turning = false));
  });

  const meridians = $derived.by(() => {
    const first = (turn.current % APART) - 90;
    return Array.from({ length: 180 / APART }, (_, i) => {
      const x = RADIUS * Math.sin(((first + i * APART) * Math.PI) / 180);
      return `M12 3A${Math.abs(x).toFixed(3)} ${RADIUS} 0 0 ${x < 0 ? 0 : 1} 12 21`;
    }).join("");
  });
</script>

<circle cx="12" cy="12" r={RADIUS} />
<path d="M3 12h18{meridians}" />
