<script lang="ts">
  import { fade } from "svelte/transition";
  import { duration } from "../lib/motion";
  import type { Picture } from "../lib/phoneTalk";

  // A picture from the television. The next one is shown once it is here; the
  // one before stays under it until then.
  let { src, class: kind = "" }: { src: Picture | undefined; class?: string } = $props();

  let shown = $state<string | null>(null);
  $effect(() => {
    const next = typeof src === "string" ? src : null;
    if (!next) return void (shown = null);
    let current = true;
    const image = new Image();
    image.src = next;
    image.decode().then(
      () => current && (shown = next),
      () => current && (shown = null),
    );
    return () => (current = false);
  });
</script>

{#key shown}
  {#if shown}<img class={kind} src={shown} alt="" draggable="false" in:fade={{ duration: duration.element }} />{/if}
{/key}
