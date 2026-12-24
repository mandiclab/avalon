<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { duration } from "../motion";
  import type { Colour } from "./light";

  // The dark room of the player, lit by the cover: a large light at the top
  // left, a smaller one down on the right. The next song's comes in over the last.
  let { colour }: { colour: Colour } = $props();

  const rgb = $derived(colour.join(" "));
  const over = (_node: Element) => ({ duration: duration.scene, easing: cubicOut, css: (t: number) => `opacity: ${t}; z-index: 1` });
  const under = (_node: Element) => ({ duration: duration.scene, css: () => "z-index: 0" });
</script>

<div class="room">
  {#key rgb}
    <div class="light" style:--light={rgb} in:over out:under></div>
  {/key}
</div>

<style>
  .room,
  .light {
    position: fixed;
    inset: 0;
  }

  .room {
    z-index: -1;
    background: #03050d;
  }

  .light {
    background:
      radial-gradient(ellipse 70% 90% at 18% 8%, rgb(var(--light) / 0.36), transparent 70%),
      radial-gradient(ellipse 60% 70% at 92% 96%, rgb(var(--light) / 0.18), transparent 70%), #03050d;
  }
</style>
