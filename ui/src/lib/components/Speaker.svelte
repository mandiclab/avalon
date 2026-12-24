<script lang="ts">
  // A loudspeaker, with as much coming out of it as it is loud (0 to 1).
  // Sized by whoever places it.
  let { level }: { level: number } = $props();
</script>

<svg viewBox="0 0 24 24" aria-hidden="true">
  <path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z" />
  {#if level > 0}
    <path d="M15.5 9a4 4 0 0 1 0 6" />
    {#if level > 0.5}<path d="M18 6.5a7.5 7.5 0 0 1 0 11" />{/if}
  {:else}
    <path d="M15.5 9.5l5 5M20.5 9.5l-5 5" />
  {/if}
</svg>

<style>
  svg {
    fill: none;
    stroke: var(--text);
    stroke-width: 1.6;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
