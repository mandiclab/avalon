<script lang="ts">
  // The sign of Media (PlaceIcon): two notes whose beam is a clapperboard, for
  // music and films alike. Chosen, the clapper is lifted and comes down: shut,
  // it is the beam of the notes; then it opens as it was.
  import { cubicInOut } from "svelte/easing";
  import { Tween } from "svelte/motion";
  import { living } from "../motion";

  let { active }: { active: boolean } = $props();

  /** How far the clapper stands open, in degrees. */
  const OPEN = 14;
  const CLAP = [
    { to: 27, duration: 420, delay: 60 },
    { to: 0, duration: 340, delay: 0 },
    { to: OPEN, duration: 760, delay: 160 },
  ];

  const clapper = new Tween(OPEN);
  $effect(() => {
    if (!active) return void clapper.set(OPEN, living.rest);
    let chosen = true;
    void (async () => {
      for (const { to, ...timing } of CLAP) if (chosen) await clapper.set(to, { ...timing, easing: cubicInOut });
    })();
    return () => (chosen = false);
  });
</script>

<path d="M8.2 17.7V9.3h12.6v8.4" />
<circle cx="5.5" cy="17.7" r="2.7" />
<circle cx="18.1" cy="17.7" r="2.7" />
<!-- Hinged where it meets the left note. -->
<path d="M8.2 5.3h12.6v4H8.2zM11.1 9.3l2.5-4M15.4 9.3l2.5-4" transform="rotate({-clapper.current} 8.2 9.3)" />
