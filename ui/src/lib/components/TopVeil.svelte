<script lang="ts">
  import type { Snippet } from "svelte";
  import { stage } from "../stage.svelte";

  // Covers scrolling up fade out before they reach the name of the screen. A
  // mask on all of them would do that, but then the graphics card makes the
  // whole screen anew twice for every frame. So what is behind them is laid over
  // their top once more, fading in the same way: it looks the same, and costs a
  // strip. It can only be done while what is behind stands still (stage.still);
  // until then they wear the mask.
  interface Props {
    /** Down from the top of the screen (vh): covers begin to fade, and are gone. */
    from: number;
    gone: number;
    /** What stands whole over the theme there, as large as the screen. */
    front?: Snippet;
  }

  let { from, gone, front }: Props = $props();

  /** The top of `still`, fading out downwards. */
  function strip(canvas: HTMLCanvasElement, still: HTMLCanvasElement) {
    canvas.width = still.width;
    canvas.height = Math.ceil((still.height * from) / 100);
    const context = canvas.getContext("2d")!;
    context.drawImage(still, 0, 0);
    const fade = context.createLinearGradient(0, (still.height * gone) / 100, 0, (still.height * from) / 100);
    fade.addColorStop(0, "#000");
    fade.addColorStop(1, "transparent");
    context.globalCompositeOperation = "destination-in";
    context.fillStyle = fade;
    context.fillRect(0, 0, canvas.width, canvas.height);
  }
</script>

{#if front}
  <div class="strip" style:height="{from}vh" style:mask-image="linear-gradient(#000 {gone}vh, transparent {from}vh)">
    <div class="screen">{@render front()}</div>
  </div>
{:else if stage.still}
  {#key stage.still}
    <canvas class="strip" use:strip={stage.still} style:height="{from}vh"></canvas>
  {/key}
{/if}

<style>
  .strip {
    position: fixed;
    top: 0;
    left: 0;
    width: 100%;
    overflow: hidden;
  }

  .screen {
    position: relative;
    width: 100vw;
    height: 100vh;
  }
</style>
