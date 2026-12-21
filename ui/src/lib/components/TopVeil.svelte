<script lang="ts">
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
  }

  let { from, gone }: Props = $props();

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

{#if stage.still}
  {#key stage.still}
    <canvas use:strip={stage.still} style:height="{from}vh"></canvas>
  {/key}
{/if}

<style>
  canvas {
    position: fixed;
    top: 0;
    left: 0;
    width: 100%;
  }
</style>
