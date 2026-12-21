<script lang="ts">
  import type { Snippet } from "svelte";
  import { DRAWN } from "../sheet";
  import { stage } from "../stage.svelte";

  // Covers scrolling up fade out before they reach the name of the screen. A
  // mask on all of them would do that, but then the graphics card makes the
  // whole screen anew twice for every frame. So what is behind them is laid over
  // their top once more, fading in the same way: it looks the same, and costs a
  // strip. It can only be done once what is behind is one picture (stage.sheet),
  // and follows it as that moves; until then they wear the mask.
  interface Props {
    /** Down from the top of the screen (vh): covers begin to fade, and are gone. */
    from: number;
    gone: number;
    /** What stands whole over the theme there, as large as the screen. */
    front?: Snippet;
  }

  let { from, gone, front }: Props = $props();

  /** The top of `sheet`, fading out downwards. */
  function strip(canvas: HTMLCanvasElement, sheet: HTMLCanvasElement) {
    canvas.width = sheet.width;
    canvas.height = Math.ceil((sheet.height * from) / 100);
    // In whole lines of the sheet, so each lies exactly over its own.
    canvas.style.height = `${(canvas.height / sheet.height) * 100}vh`;
    const context = canvas.getContext("2d")!;
    const fade = context.createLinearGradient(0, (sheet.height * gone) / 100, 0, (sheet.height * from) / 100);
    fade.addColorStop(0, "#000");
    fade.addColorStop(1, "transparent");
    context.fillStyle = fade;
    const copy = () => {
      context.globalCompositeOperation = "copy";
      context.drawImage(sheet, 0, 0);
      context.globalCompositeOperation = "destination-in";
      context.fillRect(0, 0, canvas.width, canvas.height);
    };
    copy();
    sheet.addEventListener(DRAWN, copy);
    return { destroy: () => sheet.removeEventListener(DRAWN, copy) };
  }
</script>

{#if front}
  <div class="strip" style:height="{from}vh" style:mask-image="linear-gradient(#000 {gone}vh, transparent {from}vh)">
    <div class="screen">{@render front()}</div>
  </div>
{:else if stage.sheet}
  {#key stage.sheet}
    <canvas class="strip" use:strip={stage.sheet}></canvas>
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
