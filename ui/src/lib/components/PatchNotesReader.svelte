<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { cue } from "../audio";
  import { day } from "../format";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { duration } from "../motion";
  import { go, Led, Steps, takeSpots } from "../pointer.svelte";
  import type { PatchNotes } from "../types";
  import Hints from "./Hints.svelte";

  // What changed in a game's latest update, to read from the couch, over the
  // page's frosted glass: up and down go through it, the bumpers to the next
  // ones where there are more, B closes.
  interface Props {
    notes: PatchNotes;
    /** To the next (1) or the previous (-1) ones; false at the end. */
    onStep?: ((by: 1 | -1) => boolean) | null;
    onClose: () => void;
  }

  let { notes, onStep = null, onClose }: Props = $props();

  const BULLET = "• ";
  const lines = $derived(
    notes.text.split("\n").map((line) => ({
      item: line.startsWith(BULLET),
      text: line.startsWith(BULLET) ? line.slice(BULLET.length) : line,
    })),
  );

  let room = $state(0);
  let height = $state(0);
  let shift = $state(0);
  const end = $derived(Math.max(0, height - room));
  /** One press goes on by this share of what is seen. */
  const STEP = 0.4;

  // Subscribed last, so the page underneath gets nothing while this is open.
  // There is nothing to point at here: one finger takes the text along as two do.
  const led = new Led(() => shift, () => end);
  const swipe = new Steps((by) => onStep && go(by > 0 ? "next" : "previous"), true);
  $effect(() => {
    const read = (x: number, y: number) => {
      led.by(y);
      swipe.by(x);
      shift = led.now;
    };
    const stops = [onAction(handle), takeSpots({ drag: (x, y) => read(-x, -y), scroll: read, led })];
    return () => stops.reverse().forEach((stop) => stop());
  });

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = Math.min(Math.max(shift + (action === "up" ? -1 : 1) * room * STEP, 0), end);
        if (next === shift) return cue("bump");
        shift = next;
        break;
      }
      case "previous":
      case "next":
        if (!onStep?.(action === "next" ? 1 : -1)) return cue("bump");
        shift = 0;
        cue("move");
        break;
      case "back":
        onClose();
        break;
      default:
        cue("bump");
    }
  }

  function rise(_node: Element) {
    return {
      duration: duration.element,
      easing: cubicOut,
      css: (t: number, u: number) => `opacity: ${t}; transform: translateY(${u * 2}vh)`,
    };
  }
</script>

<div class="reader" transition:rise>
  <header>
    <h1>{notes.title}</h1>
    <p>{day(notes.date)}</p>
  </header>
  <div class="window" bind:clientHeight={room}>
    <div class="text" bind:clientHeight={height} class:led={led.at !== null} style:transform="translateY({-led.now}px)">
      {#each lines as line, i (i)}
        <p class:item={line.item}>{line.text}</p>
      {/each}
    </div>
  </div>
  <div class="hints">
    <Hints
      hints={[
        ...(end > 0 ? [{ button: "volume" as const, label: say.game.scroll }] : []),
        { button: "back", label: say.common.back },
        ...(onStep ? [{ button: "bumpers" as const, label: say.game.updates }] : []),
      ]}
    />
  </div>
</div>

<style>
  .reader {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    gap: 2vh;
    padding: 17vh var(--edge) 12vh;
  }

  header p {
    margin: 0.8vh 0 0;
    font-size: 1.9vh;
    font-weight: 500;
    color: var(--text-dim);
  }

  h1 {
    margin: 0;
    font-size: 3.4vh;
    font-weight: 700;
    line-height: 1.15;
  }

  .window {
    flex: 1;
    min-height: 0;
    overflow: hidden;
    mask-image: linear-gradient(transparent, #000 3vh, #000 calc(100% - 6vh), transparent);
  }

  .text {
    max-width: 110vh;
    padding: 3vh 0 6vh;
    will-change: transform;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .text p {
    position: relative;
    margin: 0 0 1.3vh;
    font-size: 2vh;
    font-weight: 500;
    line-height: 1.5;
    overflow-wrap: break-word;
  }

  .item {
    padding-left: 2.4vh;
  }

  .item::before {
    content: "";
    position: absolute;
    top: 1.2vh;
    left: 0.4vh;
    width: 0.6vh;
    height: 0.6vh;
    background: var(--text-dim);
  }

  .hints {
    position: absolute;
    right: var(--edge);
    bottom: 5vh;
  }

  /* Two fingers take it along: close behind them, and softly to its end. */
  .text.led {
    transition-duration: var(--motion-micro);
  }
</style>
