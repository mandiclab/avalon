<script lang="ts">
  import { wordOf, type Grade } from "./quality";

  // How good a song sounds: four bars, as many of them full. Sized by the text around it.
  let { grade }: { grade: Grade } = $props();
</script>

<span class="bars" role="img" aria-label={wordOf(grade)}>
  {#each [1, 2, 3, 4] as bar (bar)}<i class:full={bar <= grade} style:height="{bar * 25}%"></i>{/each}
</span>

<style>
  .bars {
    display: inline-flex;
    flex: none;
    align-items: flex-end;
    gap: 0.28em;
    height: 0.85em;
  }

  i {
    width: 0.2em;
    background: currentColor;
    opacity: 0.25;
  }

  .full {
    opacity: 1;
  }
</style>
