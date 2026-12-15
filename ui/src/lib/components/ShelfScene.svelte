<script lang="ts">
  import { untrack } from "svelte";
  import { duration } from "../motion";

  // The scene of a shelf's theme, behind the shelf: a page of the addon that
  // brought it, sandboxed like every addon. It comes in over what was there
  // once it has loaded (the last one stays whole beneath it until then, so
  // nothing shows between two), and goes when the shelf does. It is told whether it is
  // seen (`{ type: "scene", shown }`), so it rests when it is not.
  interface Props {
    /** The page, or null for none. */
    src: string | null;
    /** It is in view now: nothing covers it and avalon is in front. */
    awake: boolean;
  }

  let { src, awake }: Props = $props();

  interface Layer {
    key: number;
    src: string;
    loaded: boolean;
    leaving: boolean;
  }
  let layers = $state<Layer[]>([]);
  const frames = $state<Record<number, HTMLIFrameElement>>({});
  let lastKey = 0;

  const tell = (key: number, shown: boolean) => frames[key]?.contentWindow?.postMessage({ type: "scene", shown }, "*");

  /** A new scene needs a moment to draw itself once its page is there. */
  const DRAWING_MS = 400;

  $effect(() => {
    const wanted = src;
    untrack(() => {
      if (wanted) layers.push({ key: ++lastKey, src: wanted, loaded: false, leaving: false });
      else leave(layers.map((layer) => layer.key));
    });
  });

  /** These fade out and go. */
  function leave(keys: number[]) {
    for (const layer of layers) if (keys.includes(layer.key)) layer.leaving = true;
    drop(keys, duration.scene);
  }

  function drop(keys: number[], after: number) {
    setTimeout(() => (layers = layers.filter((layer) => !keys.includes(layer.key))), after);
  }

  /** It comes in; once it has, the ones it covers go. */
  function arrived(layer: Layer) {
    layer.loaded = true;
    drop(layers.filter((other) => other.key < layer.key).map((other) => other.key), duration.scene + DRAWING_MS);
  }

  $effect(() => {
    for (const { key, loaded, leaving } of layers) if (loaded) tell(key, awake && !leaving);
  });
</script>

<div class="scenes" aria-hidden="true">
  {#each layers as layer (layer.key)}
    <iframe
      title=""
      sandbox="allow-scripts"
      tabindex="-1"
      src={layer.src}
      class:shown={layer.loaded && !layer.leaving}
      bind:this={frames[layer.key]}
      onload={() => arrived(layer)}
    ></iframe>
  {/each}
  <!-- Darker at the top, so the player and the profile stay clear on any scene. -->
  <div class="top" class:shown={src !== null}></div>
</div>

<style>
  .scenes,
  iframe {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    border: 0;
    pointer-events: none;
  }

  .top {
    position: absolute;
    inset: 0 0 auto;
    height: 26vh;
    background: linear-gradient(to bottom, rgb(0 0 0 / 0.55), rgb(0 0 0 / 0.3) 45%, transparent);
  }

  .top,
  iframe {
    opacity: 0;
    transition: opacity var(--motion-scene) var(--ease-scene);
  }

  .shown {
    opacity: 1;
  }
</style>
