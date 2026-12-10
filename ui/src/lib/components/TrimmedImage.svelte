<script lang="ts">
  import { drawnPart, type Drawn } from "../trim";

  // A picture (a logo) as large as its box allows, by its drawn part: the
  // empty room round the drawing is left out, so every logo fills the box the
  // same way. Until it is read, and if it cannot be, the whole picture fits
  // the box.
  let { sources, alt = "" }: { sources: string[]; alt?: string } = $props();

  // Index of the candidate being tried; moves on each time one fails to load.
  let attempt = $state(0);
  const src = $derived(sources[attempt]);
  let drawn = $state<Drawn | null>(null);
  let read = $state(false);

  $effect(() => {
    drawn = null;
    read = false;
    if (!src) return;
    let current = true;
    drawnPart(src).then((part) => {
      if (!current) return;
      drawn = part;
      read = true;
    });
    return () => (current = false);
  });
</script>

{#if src}
  <div class="box">
    {#if drawn}
      <div class="drawn" style:--aspect={drawn.aspect}>
        <img
          {src}
          {alt}
          decoding="async"
          onerror={() => attempt++}
          style:width="{100 / drawn.width}%"
          style:height="{100 / drawn.height}%"
          style:left="{(-100 * drawn.x) / drawn.width}%"
          style:top="{(-100 * drawn.y) / drawn.height}%"
        />
      </div>
    {:else}
      <img class="whole" class:read {src} {alt} decoding="async" onerror={() => attempt++} />
    {/if}
  </div>
{/if}

<style>
  .box {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    container-type: size;
  }

  .drawn {
    position: relative;
    width: min(100cqw, 100cqh * var(--aspect));
    aspect-ratio: var(--aspect);
  }

  .drawn img {
    position: absolute;
    max-width: none;
  }

  .whole {
    width: 100%;
    height: 100%;
    object-fit: contain;
    /* Not shown before it is read, so it never jumps to its size. */
    opacity: 0;
  }

  .whole.read {
    opacity: 1;
  }
</style>
