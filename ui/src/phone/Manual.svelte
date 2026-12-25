<script lang="ts">
  import { fade } from "svelte/transition";
  import { say } from "../lib/lang";
  import { duration } from "../lib/motion";
  import Icon from "./Icon.svelte";

  // A manual that is a picture of each page: one under the other. Two fingers make it larger.
  let { pages, onClose }: { pages: string[]; onClose: () => void } = $props();
</script>

<div class="manual" transition:fade={{ duration: duration.element }}>
  <div class="pages">
    {#each pages as page, i (page)}<img src={page} alt={say.phone.page(i + 1)} loading="lazy" />{/each}
  </div>
  <button class="key" aria-label={say.common.close} onclick={onClose}><Icon name="close" /></button>
</div>

<style>
  .manual {
    position: fixed;
    inset: 0;
    background: #07090f;
  }

  .pages {
    height: 100%;
    overflow: auto;
    padding: env(safe-area-inset-top) 0 calc(env(safe-area-inset-bottom) + 5rem);
    touch-action: pan-x pan-y pinch-zoom;
  }

  img {
    width: 100%;
    min-height: 40vh;
    margin-bottom: 0.5rem;
  }

  .key {
    position: absolute;
    right: var(--edge);
    bottom: calc(env(safe-area-inset-bottom) + 1.1rem);
    width: 3.6rem;
    background: #1b2030;
  }
</style>
