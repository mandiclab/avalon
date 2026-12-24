<script lang="ts">
  import { clock, positionNow, type Moment } from "../media.svelte";
  import { stage } from "../stage.svelte";

  // How far into it, in minutes and seconds, going on while it plays.
  let { now }: { now: Moment } = $props();

  let tick = $state(0);
  $effect(() => {
    if (!now.playing || stage.away) return;
    // With the song's own seconds, so it turns as the seconds do.
    let timer: ReturnType<typeof setTimeout>;
    const next = () => {
      timer = setTimeout(() => {
        tick++;
        next();
      }, 1000 - ((positionNow(now) * 1000) % 1000) + 5);
    };
    next();
    return () => clearTimeout(timer);
  });
  const text = $derived.by(() => {
    void tick;
    return clock(positionNow(now));
  });
</script>

{text}
