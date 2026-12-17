<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { imageSources } from "../api";
  import FallbackImage from "../components/FallbackImage.svelte";
  import type { Image } from "../types";
  import { smallPicture } from "./library.svelte";

  // A poster, a cover or a still of a video; its name on a plain ground when it has none.
  interface Props {
    images?: Image[];
    /** A file to show small: a large cover, or a video. */
    file?: string | null;
    /** The file is itself a picture, to be shown as it is if it cannot be made small. */
    whole?: boolean;
    title: string;
  }

  let { images = [], file = null, whole = false, title }: Props = $props();

  let made = $state<string[]>([]);
  $effect(() => {
    made = [];
    if (!file) return;
    const path = file;
    let current = true;
    smallPicture(path).then((url) => {
      if (current) made = url ? [url] : whole ? [convertFileSrc(path)] : [];
    });
    return () => (current = false);
  });
</script>

<div class="picture">
  <FallbackImage sources={[...made, ...imageSources(images)]} alt={title}>
    {#snippet fallback()}<span>{title}</span>{/snippet}
  </FallbackImage>
</div>

<style>
  .picture {
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: linear-gradient(150deg, #1c2546, #0a0d18 75%);
  }

  span {
    display: grid;
    place-items: center;
    height: 100%;
    padding: 1.4vh;
    overflow: hidden;
    font-size: 1.9vh;
    font-weight: 600;
    text-align: center;
    overflow-wrap: anywhere;
  }
</style>
