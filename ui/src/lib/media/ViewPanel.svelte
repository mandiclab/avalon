<script lang="ts" module>
  export type Choice =
    /** Goes through its values with left and right. */
    | { name: string; value: string; turn: (by: 1 | -1) => boolean }
    /** Turned on and off; `carry` moves it among those like it. */
    | { name: string; on: boolean; flip: () => void; carry?: (by: 1 | -1) => boolean };
</script>

<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { fly } from "svelte/transition";
  import { cue } from "../audio";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import Switch from "../components/Switch.svelte";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { duration } from "../motion";
  import { takeSpots, tappable } from "../pointer.svelte";

  // How a part of Media looks, or the film that is on, on a panel at the right
  // edge. What is under it follows at once, so it is seen while it is chosen. B,
  // or the button that opened it, closes it.
  let { title, choices, onClose }: { title: string; choices: Choice[]; onClose: () => void } = $props();

  let at = $state(0);
  /** The row is picked up: up and down carry it. */
  let carried = $state(false);
  let held = false;
  const choice = $derived(choices[Math.min(at, choices.length - 1)]);

  // Subscribed last, so what is under it gets nothing while it is open.
  let root: HTMLElement;
  $effect(() => {
    const stops = [onAction(handle), takeSpots({ root: () => root, here: () => `${at}`, choose: (spot) => pointTo(Number(spot)), carries: () => carried, outside: true })];
    return () => stops.reverse().forEach((stop) => stop());
  });

  /** One that is carried goes there, past those between. */
  function pointTo(to: number) {
    if (!carried) at = to;
    while (carried && at !== to) {
      const by = to > at ? 1 : -1;
      if (!("carry" in choice) || !choice.carry?.(by)) return;
      at += by;
    }
  }

  const turnTo = (i: number, by: 1 | -1) => () => {
    at = i;
    const one = choices[i];
    cue("turn" in one && one.turn(by) ? "move" : "bump");
  };

  function pickUp(byTrigger: boolean) {
    if (!("carry" in choice) || !choice.carry) return cue("bump");
    carried = true;
    held = byTrigger;
    cue("pickup");
  }

  function putDown() {
    carried = false;
    cue("drop");
  }

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const by = action === "up" ? -1 : 1;
        if (carried) {
          if (!("carry" in choice) || !choice.carry?.(by)) return cue("bump");
          at += by;
          return;
        }
        if (!choices[at + by]) return cue("bump");
        at += by;
        return;
      }
      case "left":
      case "right": {
        if (carried || !("turn" in choice) || !choice.turn(action === "left" ? -1 : 1)) return cue("bump");
        return;
      }
      case "confirm":
        if (carried) return putDown();
        if ("turn" in choice) return choice.turn(1) ? undefined : cue("bump");
        cue(choice.on ? "toggleOff" : "toggleOn");
        return choice.flip();
      case "grab":
        return pickUp(true);
      case "drop":
        return carried && held ? putDown() : undefined;
      case "pause":
        if (carried) return putDown();
        if ("carry" in choice && choice.carry) return pickUp(false);
        break;
      case "back":
        if (carried) return putDown();
        break;
      case "options":
        break;
      default:
        return cue("bump");
    }
    cue("menuClose");
    onClose();
  }

  const hints = $derived.by((): Hint[] => {
    if (carried) return [{ button: "volume", label: say.common.move }, { button: "confirm", label: say.common.place }];
    const close: Hint = { button: "back", label: say.common.close };
    if ("turn" in choice) return [{ button: "move", label: say.media.change }, close];
    if (!choice.carry) return [{ button: "confirm", label: choice.on ? say.media.turnOff : say.media.turnOn }, close];
    return [{ button: "confirm", label: choice.on ? say.common.hide : say.common.show }, { button: "pause", label: say.common.move }, close];
  });
</script>

<div class="panel" data-inside bind:this={root} role="dialog" aria-label={title} transition:fly={{ x: "100%", opacity: 1, duration: duration.screen, easing: cubicOut }}>
  <h2>{title}</h2>
  <ul>
    {#each choices as one, i (one.name)}
      <li data-spot={i} class:focused={i === at} class:carried={carried && i === at}>
        <span class="name">{one.name}</span>
        {#if "turn" in one}
          <span class="value">
            <svg viewBox="0 0 24 24" aria-hidden="true" {@attach tappable(turnTo(i, -1))}><path d="M15 5l-7 7 7 7" /></svg>
            {one.value}
            <svg viewBox="0 0 24 24" aria-hidden="true" {@attach tappable(turnTo(i, 1))}><path d="M9 5l7 7-7 7" /></svg>
          </span>
        {:else}
          <Switch on={one.on} label={one.name} />
        {/if}
      </li>
    {/each}
  </ul>
  <Hints {hints} />
</div>

<style>
  .panel {
    position: fixed;
    top: 0;
    right: 0;
    bottom: 0;
    z-index: 5;
    display: flex;
    flex-direction: column;
    width: 62vh;
    padding: 6vh 4vh 5vh;
    background: #080a12;
  }

  h2 {
    margin: 0 0 4vh;
    font-size: 3.4vh;
    font-weight: 600;
  }

  ul {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 1.4vh;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 2vh;
    height: 7.6vh;
    padding: 0 2.4vh;
    background: rgb(255 255 255 / 0.05);
    transition: transform var(--motion-element) var(--ease-out);
  }

  li::after {
    content: "";
    position: absolute;
    inset: 0;
    outline: 0.35vh solid var(--accent);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .focused::after {
    opacity: 1;
  }

  .carried {
    transform: scale(1.04);
  }

  .name {
    overflow: hidden;
    font-size: 2.2vh;
    font-weight: 600;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .value {
    display: flex;
    flex: none;
    align-items: center;
    gap: 1vh;
    font-size: 2.1vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.8);
  }

  /* Which way it can go is shown only where the cursor is. */
  .value svg {
    width: 2vh;
    height: 2vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 2.2;
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .focused .value svg {
    opacity: 0.8;
  }
</style>
