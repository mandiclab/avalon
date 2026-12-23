<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import type { TransitionConfig } from "svelte/transition";
  import { imageSources } from "../api";
  import { firstDecoded } from "../images";
  import { duration } from "../motion";
  import type { Image } from "../types";
  import Art from "./Art.svelte";

  // The picture of a film or a series behind what is said of it, darker where
  // the words are. Behind a page it has a ground of its own; behind the shelves
  // it follows the cursor once that rests, each picture coming in over the one
  // before, and where there is none avalon's theme shows.
  interface Props {
    images: Image[];
    behind: "page" | "shelves" | "wall";
    /** Turned off there are no pictures. */
    on?: boolean;
    /** The picture that stands whole on the screen, null where there is none, undefined while they change. */
    whole?: string | null;
  }

  let { images, behind, on = true, whole = $bindable() }: Props = $props();

  /** The cursor going past is not followed. */
  const RESTS_MS = 180;

  let src = $state<string | undefined>();
  const list = $derived(on ? imageSources(images).join("\n") : "");
  $effect(() => {
    const sources = list ? list.split("\n") : [];
    let current = true;
    const look = () => firstDecoded(sources).then((found) => current && (src = found));
    const rest = setTimeout(look, behind === "page" || !on ? 0 : RESTS_MS);
    return () => {
      current = false;
      clearTimeout(rest);
    };
  });

  $effect(() => {
    const now = src ?? null;
    whole = undefined;
    const settled = setTimeout(() => (whole = now), duration.scene + 50);
    return () => clearTimeout(settled);
  });

  function come(_node: Element): TransitionConfig {
    return { duration: duration.scene, easing: cubicOut, css: (t) => `opacity: ${t}` };
  }

  /** Under the next one it stays whole until that covers it. With the screen or the page it is on it goes as they do. */
  const go = (node: Element) => () => (src ? { duration: duration.scene } : come(node));
</script>

{#if behind === "page"}<div class="ground"></div>{/if}
{#key src}
  <div class="art" in:come out:go>{#if src}<Art {src} {behind} />{/if}</div>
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

</style>
