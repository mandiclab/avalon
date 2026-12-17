<script lang="ts">
  import type { Snippet } from "svelte";
  import { drawnPart, type Drawn } from "../trim";

  // A picture (a logo) as large as its box allows, by its drawn part: the
  // empty room round the drawing is left out, so every logo fills the box the
  // same way. Until it is read, and if it cannot be, the whole picture fits
  // the box.
  interface Props {
    sources: string[];
    alt?: string;
    /** Where it stands in a box it does not fill: its middle, its lower left corner, or its upper right one. */
    stands?: "middle" | "corner" | "top-right";
    /** It stands on a dark picture: a mostly dark drawing is edged with light, so it can be read. */
    lit?: boolean;
    /** Shown when no candidate loads. */
    fallback?: Snippet;
  }

  let { sources, alt = "", stands = "middle", lit = false, fallback }: Props = $props();

  /** A drawing at least this dark (its share of dark) is lost on a dark picture. */
  const MOSTLY_DARK = 0.45;

  // Index of the candidate being tried; moves on each time one fails to load.
  let attempt = $state(0);
  // Other art (the user chose some): from the best one again.
  const list = $derived(sources.join());
  $effect.pre(() => {
    void list;
    attempt = 0;
  });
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
  <div class="box {stands}">
    {#if drawn}
      <div class="drawn" class:edged={lit && drawn.dark >= MOSTLY_DARK} style:--aspect={drawn.aspect}>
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
{:else}
  {@render fallback?.()}
{/if}

<style>
  .box {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    container-type: size;
  }

  .corner {
    place-items: end start;
  }

  .corner .whole {
    object-position: left bottom;
  }

  .top-right {
    place-items: start end;
  }

  .top-right .whole {
    object-position: right top;
  }

  .drawn {
    position: relative;
    width: min(100cqw, 100cqh * var(--aspect));
    aspect-ratio: var(--aspect);
  }

  .edged {
    filter: drop-shadow(0 0 0.12vh rgb(255 255 255 / 0.95)) drop-shadow(0 0 0.12vh rgb(255 255 255 / 0.6));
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
