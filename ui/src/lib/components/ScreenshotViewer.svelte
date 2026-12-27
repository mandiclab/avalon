<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { imageSources } from "../api";
  import { cue } from "../audio";
  import { dayOf } from "../format";
  import { FROST, frost } from "../frost";
  import { firstDecoded, firstImage } from "../images";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { duration, focusPull } from "../motion";
  import { go, Steps, takeSpots } from "../pointer.svelte";
  import type { Screenshot } from "../types";
  import Hints from "./Hints.svelte";

  // The player's screenshots of a game over the whole screen: left and right
  // go through them, B closes. From one to the next as a lens does it: the
  // picture goes out of focus, its colours melt into those of the next one, and
  // that comes into focus. What is out of focus is a small copy that is there at
  // once, so the screen is never empty, however fast they are gone through.
  interface Props {
    shots: Screenshot[];
    /** The one shown (the row beneath follows). */
    at: number;
    onClose: () => void;
  }

  let { shots, at = $bindable(), onClose }: Props = $props();

  const source = (index: number) => (shots[index] ? imageSources([shots[index].image]) : []);

  /** The pictures on screen, the one coming on top; those under it go once it covers them. */
  interface Layer {
    key: number;
    /** What its soft copy is made of. */
    small: HTMLImageElement | undefined;
  }
  let layers = $state.raw<Layer[]>([]);
  /** The one in focus, once it can be: read, decoded, and still the one wanted. */
  let sharp = $state.raw<{ key: number; src: string } | null>(null);
  let nextKey = 0;
  /** The next one sets off once the last is this far on its way (ms): a few at once at most, however fast they are asked for. */
  const APART_MS = duration.glide / 2;
  let last = -Infinity;

  $effect(() => {
    const index = at;
    let current = true;
    let timer = 0;
    const small = firstImage([...(shots[index] ? imageSources([shots[index].thumbnail]) : []), ...source(index)]);
    const large = firstDecoded(source(index));
    small.then((small) => {
      if (!current) return;
      timer = window.setTimeout(() => {
        last = performance.now();
        const key = ++nextKey;
        layers = [...layers, { key, small }];
        sharp = null;
        large.then((src) => {
          if (!current) return;
          if (src) sharp = { key, src };
          for (const beside of [index + 1, index - 1]) void firstDecoded(source(beside));
        });
      }, last + APART_MS - performance.now());
    });
    return () => {
      current = false;
      clearTimeout(timer);
    };
  });

  /** Its soft copy covers all there is under it. */
  function arrived(key: number) {
    layers = layers.slice(Math.max(layers.findIndex((layer) => layer.key === key), 0));
  }

  const soften = (canvas: HTMLCanvasElement, small: HTMLImageElement | undefined) => {
    if (small) frost(small, canvas);
  };

  // Subscribed last, so the page underneath gets nothing while this is open.
  $effect(() => {
    const stops = [onAction(handle), takeSpots({ drag: (x) => swipe.by(-x), scroll: (x) => swipe.by(x) })];
    return () => stops.reverse().forEach((stop) => stop());
  });
  /** One go of the fingers is one picture. */
  const swipe = new Steps((by) => shots[at + by] && go(by > 0 ? "right" : "left"), true);

  function handle(action: Action) {
    switch (action) {
      case "left":
      case "right": {
        const next = at + (action === "left" ? -1 : 1);
        if (!shots[next]) return cue("bump");
        at = next;
        break;
      }
      case "back":
        onClose();
        break;
      default:
        cue("bump");
    }
  }

  const when = $derived(shots[at]?.taken);
  const taken = $derived(when ? dayOf(new Date(when)) : null);
  const soft = { duration: duration.element, easing: cubicOut };
</script>

<div class="viewer" transition:fade={soft}>
  {#each layers as layer (layer.key)}
    <div class="picture" in:focusPull={{ of: "soft" }} onintroend={() => arrived(layer.key)}>
      <canvas width={FROST.width} height={FROST.height} use:soften={layer.small}></canvas>
      {#if sharp?.key === layer.key}
        <img src={sharp.src} alt="" decoding="sync" transition:focusPull={{ of: "sharp" }} />
      {/if}
    </div>
  {/each}
  <div class="foot">
    <span>{at + 1} / {shots.length}{#if taken}<em>{taken}</em>{/if}</span>
    <Hints
      hints={[
        ...(shots.length > 1 ? [{ button: "move" as const, label: say.common.screenshots }] : []),
        { button: "back", label: say.common.back },
      ]}
    />
  </div>
</div>

<style>
  .viewer,
  .picture,
  canvas,
  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }

  .viewer {
    /* Over the page's cover too. */
    z-index: 2;
    background: #000;
  }

  img {
    object-fit: contain;
  }

  .foot {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    height: 18vh;
    padding: 0 var(--edge) 5vh;
    font-size: 1.9vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    background: linear-gradient(to top, rgb(0 0 0 / 0.7), transparent);
  }

  em {
    margin-left: 2.4vh;
    font-style: normal;
    font-weight: 500;
    color: rgb(244 244 245 / 0.7);
  }
</style>
