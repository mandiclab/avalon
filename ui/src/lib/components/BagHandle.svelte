<script lang="ts">
  // The handle of the Store's bag (PlaceIcon), hinged on the bag's mouth.
  // Chosen, it folds over towards you and lies down on the bag's front, which
  // leaves the bag open; when the cursor leaves, it comes back up.
  // Its line is worked out for every frame, the way the handle looks from the
  // front at that moment. Squeezed by a transform instead, the line would get
  // thinner and blur on the way.
  import { untrack } from "svelte";
  import { cubicInOut, quartOut } from "svelte/easing";
  import { Tween } from "svelte/motion";

  let { active }: { active: boolean } = $props();

  // 0 standing, 1 lying down. Folding, it gathers itself, moves and settles;
  // going back it answers at once and lands softly, like the knobs of Settings.
  const fold = new Tween(untrack(() => (active ? 1 : 0)));
  $effect(() => {
    if (active) fold.set(1, { duration: 1000, easing: cubicInOut });
    else fold.set(0, { duration: 900, easing: quartOut });
  });

  /** How tall it looks lying down (standing: 1). It points down, and leans on
      the bag, so it looks a little shorter. */
  const LYING = -0.9;
  /** How far away the eye is, on the icon's grid: what comes closer looks larger. */
  const EYE = 40;

  const line = $derived.by(() => {
    const height = 1 + (LYING - 1) * fold.current;
    const reach = Math.sqrt(1 - height * height);
    // Where a point of the standing handle is now (x and y from the middle of the hinge).
    const at = (x: number, y: number) => {
      const closer = EYE / (EYE - y * reach);
      return `${12 + x * closer} ${9 - y * height * closer}`;
    };
    // Two short sides with half a circle over them.
    return `M${at(-3.5, 0)}L${at(-3.5, 2)}C${at(-3.5, 3.933)} ${at(-1.933, 5.5)} ${at(0, 5.5)}S${at(3.5, 3.933)} ${at(3.5, 2)}L${at(3.5, 0)}`;
  });
</script>

<path d={line} />
