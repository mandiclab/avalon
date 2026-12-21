<script lang="ts">
  import TrimmedImage from "../components/TrimmedImage.svelte";
  import { nameOf, type Film, type Series } from "./library.svelte";

  // The name of a film or a series as it is drawn on its posters, or in letters
  // where it has no drawing.
  let { of, small = false }: { of: Film | Series; small?: boolean } = $props();

  const logo = $derived(of.about?.logo);
</script>

{#snippet letters()}<h2 class:small>{nameOf(of)}</h2>{/snippet}

{#if logo}
  <div class="logo" class:small><TrimmedImage sources={[logo]} alt={nameOf(of)} stands="corner" lit fallback={letters} /></div>
{:else}
  {@render letters()}
{/if}

<style>
  .logo {
    position: relative;
    width: 56vh;
    height: 16vh;
    margin-bottom: 3vh;
  }

  .logo.small {
    width: 36vh;
    height: 10vh;
    margin-bottom: 2.2vh;
  }

  h2 {
    margin: 0;
    font-size: 5.6vh;
    font-weight: 600;
    line-height: 1.1;
  }

  /* In place of a drawing that could not be had. */
  .logo h2 {
    position: absolute;
    bottom: 0;
  }

  h2.small {
    font-size: 3.6vh;
  }
</style>
