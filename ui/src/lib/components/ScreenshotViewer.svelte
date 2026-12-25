<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { imageSources } from "../api";
  import { cue } from "../audio";
  import { dayOf } from "../format";
  import { firstDecoded } from "../images";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { duration } from "../motion";
  import { go, Steps, takeSpots } from "../pointer.svelte";
  import type { Screenshot } from "../types";
  import Hints from "./Hints.svelte";

  // The player's screenshots of a game over the whole screen: left and right
  // go through them, B closes.
  interface Props {
    shots: Screenshot[];
    /** The one shown (the row beneath follows). */
    at: number;
    onClose: () => void;
  }

  let { shots, at = $bindable(), onClose }: Props = $props();

  const source = (index: number) => (shots[index] ? imageSources([shots[index].image]) : []);

  // Each is shown only once decoded, the last one staying until then; the
  // neighbours are made ready meanwhile.
  let shown = $state<string | null>(null);
  $effect(() => {
    const index = at;
    let current = true;
    firstDecoded(source(index)).then((src) => {
      if (!current) return;
      shown = src ?? null;
      for (const beside of [index + 1, index - 1]) void firstDecoded(source(beside));
    });
    return () => (current = false);
  });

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
  /** The old picture stays under the new one until that has fully come. */
  const beneath = (_node: Element) => ({ duration: duration.element });
</script>

<div class="viewer" transition:fade={soft}>
  {#key shown}
    {#if shown}
      <img src={shown} alt="" in:fade|global={soft} out:beneath />
    {/if}
  {/key}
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
