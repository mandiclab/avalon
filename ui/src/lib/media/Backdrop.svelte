<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import type { TransitionConfig } from "svelte/transition";
  import { imageSources } from "../api";
  import { firstDecoded } from "../images";
  import { duration } from "../motion";
  import type { Image } from "../types";

  // The picture of a film or a series behind what is said of it, darker where
  // the words are. Behind a page it has a ground of its own; behind the shelves
  // it follows the cursor once that rests, each picture coming in over the one
  // before, and where there is none avalon's theme shows.
  interface Props {
    images: Image[];
    behind: "page" | "shelves" | "wall";
  }

  let { images, behind }: Props = $props();

  /** The cursor going past is not followed. */
  const RESTS_MS = 180;

  let src = $state<string | undefined>();
  const list = $derived(imageSources(images).join("\n"));
  $effect(() => {
    const sources = list ? list.split("\n") : [];
    let current = true;
    const look = () => firstDecoded(sources).then((found) => current && (src = found));
    const rest = setTimeout(look, behind === "page" ? 0 : RESTS_MS);
    return () => {
      current = false;
      clearTimeout(rest);
    };
  });

  function come(_node: Element): TransitionConfig {
    return { duration: duration.scene, easing: cubicOut, css: (t) => `opacity: ${t}` };
  }

  /** Under the next one it stays whole until that covers it. */
  const go = (node: Element) => () => (src ? { duration: duration.scene } : come(node));
</script>

{#if behind === "page"}<div class="ground"></div>{/if}
{#key src}
  {#if src}<div class="art {behind}" in:come|global out:go|global><img {src} alt="" /></div>{/if}
{/key}

<style>
  .ground,
  .art {
    position: fixed;
    inset: 0;
  }

  .ground {
    background: radial-gradient(circle at 70% 30%, #18203c, #070911 75%);
  }

  .art {
    background: #070911;
  }

  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 50% 20%;
  }

  .art::after {
    content: "";
    position: absolute;
    inset: 0;
  }

  .page::after {
    background:
      linear-gradient(to right, rgb(5 7 14 / 0.95) 15%, rgb(5 7 14 / 0.45) 65%, rgb(5 7 14 / 0.25)),
      linear-gradient(to top, rgb(5 7 14 / 0.9), transparent 50%);
  }

  /* Words on the left, the cards along the foot, the name of the screen on top. */
  .shelves::after {
    background:
      linear-gradient(to right, rgb(5 7 14 / 0.88) 10%, rgb(5 7 14 / 0.5) 55%, rgb(5 7 14 / 0.12) 90%),
      linear-gradient(to top, rgb(5 7 14 / 0.92) 12%, rgb(5 7 14 / 0.55) 48%, transparent 75%),
      linear-gradient(rgb(5 7 14 / 0.6), transparent 22%);
  }

  /* Cards everywhere: it is only felt. */
  .wall::after {
    background: linear-gradient(rgb(5 7 14 / 0.72), rgb(5 7 14 / 0.88) 45%);
  }
</style>
