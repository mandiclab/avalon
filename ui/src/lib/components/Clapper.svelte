<script lang="ts">
  // The clapperboard of Media (PlaceIcon), with a play sign on it. Chosen, its
  // arm is lifted and comes down once: the film starts.
  import { cubicInOut } from "svelte/easing";
  import { Tween } from "svelte/motion";
  import { living } from "../motion";

  let { active }: { active: boolean } = $props();

  const OPEN_DEG = 24;
  const arm = new Tween(0);
  $effect(() => {
    if (!active) return void arm.set(0, living.rest);
    let chosen = true;
    arm.set(OPEN_DEG, { duration: 620, easing: cubicInOut, delay: 60 }).then(() => {
      if (chosen) arm.set(0, { duration: 460, easing: cubicInOut });
    });
    return () => (chosen = false);
  });
</script>

<path d="M3 8.5h18v11H3zM10.2 11.2v5.6l4.6-2.8z" />
<!-- Hinged where it meets the board's left corner. -->
<path d="M3 4.5h18v4H3zM6.5 8.5l2.5-4M11 8.5l2.5-4M15.5 8.5l2.5-4" transform="rotate({-arm.current} 3 8.5)" />
