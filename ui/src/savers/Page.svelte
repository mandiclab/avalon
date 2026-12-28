<script lang="ts">
  import { onPace, pace } from "../lib/pace";

  // A saver an addon brings: a page of it over the whole screen, sandboxed like
  // every addon, there only while it is seen. It is told avalon's beat, as the
  // shelves' scenes are (lib/components/ShelfScene.svelte).
  let { page }: { page: string } = $props();

  let frame: HTMLIFrameElement;
  let loaded = $state(false);
  const tell = () => {
    const beat = { every: pace.beat, at: performance.timeOrigin + pace.grid };
    frame.contentWindow?.postMessage({ type: "saver", beat }, "*");
  };
  $effect(() => {
    if (!loaded) return;
    tell();
    return onPace(tell);
  });
</script>

<iframe title="" sandbox="allow-scripts" tabindex="-1" aria-hidden="true" src={page} bind:this={frame} onload={() => (loaded = true)}></iframe>

<style>
  iframe {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    border: 0;
    pointer-events: none;
    background: #000;
  }
</style>
