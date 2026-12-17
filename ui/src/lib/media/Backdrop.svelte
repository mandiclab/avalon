<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { imageSources } from "../api";
  import { firstDecoded } from "../images";
  import { duration } from "../motion";
  import type { Image } from "../types";

  // A film's or a series' picture behind its page, darker where the words are.
  let { images }: { images: Image[] } = $props();

  let src = $state<string | undefined>();
  const list = $derived(imageSources(images).join("\n"));
  $effect(() => {
    let current = true;
    firstDecoded(list ? list.split("\n") : []).then((found) => current && (src = found));
    return () => (current = false);
  });
</script>

<div class="ground"></div>
{#if src}
  <div class="art" in:fade={{ duration: duration.scene, easing: cubicOut }}><img {src} alt="" /></div>
{/if}

<style>
  .ground,
  .art {
    position: fixed;
    inset: 0;
  }

  .ground {
    background: radial-gradient(circle at 70% 30%, #18203c, #070911 75%);
  }

  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .art::after {
    content: "";
    position: absolute;
    inset: 0;
    background:
      linear-gradient(to right, rgb(5 7 14 / 0.95) 15%, rgb(5 7 14 / 0.45) 65%, rgb(5 7 14 / 0.25)),
      linear-gradient(to top, rgb(5 7 14 / 0.9), transparent 50%);
  }
</style>
