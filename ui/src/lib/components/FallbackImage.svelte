<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    /** Candidate URLs, best first. */
    sources: string[];
    alt?: string;
    /** Shown when no candidate loads. */
    fallback?: Snippet;
    /** Told the picture once it is there, with its own size. */
    onSeen?: (picture: HTMLImageElement) => void;
  }

  let { sources, alt = "", fallback, onSeen }: Props = $props();

  // Index of the candidate being tried; moves on each time one fails to load.
  let attempt = $state(0);
  // Other art (the user chose some): from the best one again.
  const list = $derived(sources.join());
  $effect.pre(() => {
    void list;
    attempt = 0;
  });
  const src = $derived(sources[attempt]);
</script>

{#if src}
  <img {src} {alt} loading="lazy" decoding="async" onerror={() => attempt++} onload={({ currentTarget }) => onSeen?.(currentTarget as HTMLImageElement)} />
{:else}
  {@render fallback?.()}
{/if}

<style>
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
</style>
