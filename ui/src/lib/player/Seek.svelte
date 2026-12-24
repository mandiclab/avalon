<script lang="ts">
  import Progress from "../components/Progress.svelte";
  import type { Moment } from "../media.svelte";

  // How far the song is, across the whole screen.
  let { now, focused }: { now: Moment; focused: boolean } = $props();
</script>

<div class="seek" class:focused><Progress {now} /></div>

<style>
  .seek {
    --dot: 1.5vh;
    --line: 0.36vh;
    position: relative;
  }

  .seek::after {
    content: "";
    position: absolute;
    inset: -0.7vh -1.2vh;
    outline: 0.35vh solid var(--accent);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .focused::after {
    opacity: 1;
  }
</style>
