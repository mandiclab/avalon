<script lang="ts">
  import { untrack } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import Hints from "../components/Hints.svelte";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { duration } from "../motion";
  import { Led, takeSpots } from "../pointer.svelte";
  import type { Choice } from "./page";

  // A page's list to choose from (a country, a language), as avalon's own: up
  // and down go through it, the bumpers a screenful at a time.
  interface Props {
    options: Choice[];
    chosen: number;
    onChoose: (index: number) => void;
    onClose: () => void;
  }

  let { options, chosen, onChoose, onClose }: Props = $props();

  const ROW_VH = 6.4;
  /** Rows on the screen; only they and a few around them are drawn. */
  const SEEN = 11;
  const AROUND = 3;
  let index = $state(untrack(() => Math.max(chosen, 0)));
  const most = $derived(Math.max(options.length - SEEN, 0));
  /** The first row seen; two fingers take the list anywhere. */
  const led = new Led(() => Math.min(Math.max(index - (SEEN >> 1), 0), most), () => most);
  const top = $derived(Math.floor(led.now));
  const drawn = $derived(options.map((option, i) => ({ ...option, i })).slice(Math.max(top - AROUND, 0), top + SEEN + AROUND));

  let root: HTMLElement;
  $effect(() => {
    const stops = [
      onAction(handle),
      takeSpots({
        root: () => root,
        here: () => `${index}`,
        choose: (spot) => (index = Number(spot)),
        scroll: (_, y) => led.by((y / innerHeight) * (100 / ROW_VH)),
        led,
        outside: true,
      }),
    ];
    return () => stops.reverse().forEach((stop) => stop());
  });

  function go(by: number) {
    const next = Math.min(Math.max(index + by, 0), options.length - 1);
    cue(next === index ? "bump" : "move");
    index = next;
  }

  function handle(action: Action) {
    switch (action) {
      case "up":
        return go(-1);
      case "down":
        return go(1);
      case "previous":
        return go(-SEEN);
      case "next":
        return go(SEEN);
      case "confirm":
        return options[index] && !options[index].off ? onChoose(index) : cue("bump");
      case "back":
        return onClose();
      default:
        cue("bump");
    }
  }
</script>

<div class="veil" transition:fade={{ duration: duration.element, easing: cubicOut }}></div>
<div class="panel" data-inside bind:this={root} role="listbox" transition:fade={{ duration: duration.micro, easing: cubicOut }}>
  <div class="seen" style:height="{Math.min(options.length, SEEN) * ROW_VH}vh">
    <ul class:led={led.at !== null} style:transform="translateY({-led.now * ROW_VH}vh)">
      {#each drawn as { label, off, i } (i)}
        <li data-spot={i} class:focused={i === index} class:off style:top="{i * ROW_VH}vh" style:line-height="{ROW_VH}vh">{label}</li>
      {/each}
    </ul>
  </div>
  <Hints
    hints={[
      { button: "confirm", label: say.common.choose },
      { button: "back", label: say.common.close },
    ]}
  />
</div>

<style>
  .veil {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 0.72);
  }

  .panel {
    position: fixed;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 3vh;
  }

  .seen {
    width: 80vh;
    overflow: hidden;
    background: rgb(14 18 32 / 0.96);
  }

  ul {
    position: relative;
    margin: 0;
    padding: 0;
    list-style: none;
    transition: transform var(--motion-element) var(--ease-out);
  }

  li {
    position: absolute;
    right: 0;
    left: 0;
    padding: 0 2.6vh;
    overflow: hidden;
    font-size: 2.2vh;
    font-weight: 600;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .off {
    opacity: 0.4;
  }

  .focused {
    background: var(--glass-chosen);
    outline: 0.3vh solid var(--accent);
    outline-offset: -0.3vh;
  }

  /* Two fingers take it along: close behind them, and softly to its end. */
  ul.led {
    transition-duration: var(--motion-micro);
  }
</style>
