<script lang="ts" module>
  export interface MenuOption {
    label: string;
    /** Line icon on a 24 grid. */
    icon: string;
    run: () => void;
  }
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { duration } from "../motion";
  import { takeSpots } from "../pointer.svelte";
  import Hints from "./Hints.svelte";

  // A menu over everything: the system menu (the controller's main button) and
  // a game's options. The scene darkens; each option is a bar of dark glass with
  // its icon and words in white. Up/down choose, A runs, B closes.
  interface Props {
    /** Shown above the options (e.g. the game's name). */
    title?: string;
    /** Said under the title, a line each; the last one is what is happening now. */
    lines?: string[];
    options: MenuOption[];
    /** The option the cursor starts on. */
    start?: number;
    onClose: () => void;
  }

  let { title, lines = [], options, start = 0, onClose }: Props = $props();

  // Opening and closing are the same: the scene darkens (or clears) in one short
  // fade (element), quick from the first frame, and the options come and go
  // quicker still (micro). Their fades are global: inside their own blocks they
  // would otherwise not play when the whole menu goes, and the options would
  // stay solid until the darkness had lifted.
  const veil = { duration: duration.element, easing: cubicOut };
  const quick = { duration: duration.micro, easing: cubicOut };

  // svelte-ignore state_referenced_locally
  let index = $state(start);
  // Another menu in its place (one option opened it): from its own start.
  $effect.pre(() => {
    void title;
    index = untrack(() => start);
  });

  // Subscribed last, so the view underneath gets nothing while the menu is open.
  let root: HTMLElement;
  $effect(() => {
    const stops = [
      onAction(handle),
      takeSpots({ root: () => root, here: () => `${index}`, choose: (spot) => (index = Number(spot)), outside: true }),
    ];
    return () => stops.reverse().forEach((stop) => stop());
  });

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = Math.min(Math.max(index + (action === "up" ? -1 : 1), 0), options.length - 1);
        if (next === index) cue("bump");
        index = next;
        break;
      }
      case "left":
      case "right":
        cue("bump");
        break;
      case "confirm":
        options[index].run();
        break;
      case "back":
      case "options":
        onClose();
        break;
    }
  }
</script>

<div class="system" role="dialog" aria-label={title ?? say.common.menu} bind:this={root}>
  <div class="veil" transition:fade={veil}></div>
  <div class="panel" data-inside>
    <!-- A menu opened from this one fades over it, in the same place. -->
    <div class="lists">
      {#key title}
        <div class="list">
          {#if title}
            <h2 transition:fade|global={quick}>{title}</h2>
          {/if}
          {#if lines.length > 0}
            <div class="lines" transition:fade|global={quick} aria-live="polite">
              {#each lines as line, i (i)}<p>{line}</p>{/each}
            </div>
          {/if}
          <ul class="options">
            {#each options as option, i (i)}
              <li class:focused={i === index} data-spot={i} transition:fade|global={quick}>
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d={option.icon} /></svg>
                {option.label}
              </li>
            {/each}
          </ul>
        </div>
      {/key}
    </div>
    <div transition:fade={quick}>
      <Hints
        hints={[
          { button: "confirm", label: say.common.select },
          { button: "back", label: say.common.close },
        ]}
      />
    </div>
  </div>
</div>

<style>
  /* Last in the page, so on top of everything. */
  .system,
  .veil {
    position: absolute;
    inset: 0;
  }

  .system {
    display: grid;
    place-items: center;
  }

  .veil {
    background: rgb(0 0 0 / 0.72);
  }

  /* Relative: drawn above the veil. */
  .panel {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4vh;
  }

  .lists {
    display: grid;
    align-items: center;
  }

  .list {
    grid-area: 1 / 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2.8vh;
  }

  h2 {
    margin: 0;
    font-size: 2.4vh;
    font-weight: 600;
    text-align: center;
  }

  /* On a dark of their own: what is under the veil would run through the words. */
  .lines {
    padding: 1.8vh 3vh;
    background: rgb(5 7 14 / 0.92);
    box-shadow: inset 0 0 0 0.15vh var(--glass-line);
    display: flex;
    flex-direction: column;
    gap: 1vh;
    margin-bottom: 1vh;
    font-size: 2vh;
    font-weight: 500;
    text-align: center;
  }

  p {
    margin: 0;
    opacity: 0.66;
  }

  p:last-child {
    font-weight: 600;
    opacity: 1;
  }

  .options {
    display: flex;
    flex-direction: column;
    gap: 2.4vh;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* The chosen one is a little larger, lighter and in a white frame, which
     comes by its opacity so all of its motion stays on the GPU. */
  li {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 1.4vh;
    /* All as wide as the widest of them (a game's whole name fits). */
    min-width: 48vh;
    white-space: nowrap;
    padding: 1.8vh 3vh;
    background: var(--glass);
    box-shadow: inset 0 0 0 0.15vh var(--glass-line);
    font-size: 2.8vh;
    font-weight: 700;
    transition: transform var(--motion-element) var(--ease-out);
  }

  li::after {
    content: "";
    position: absolute;
    inset: 0;
    background: var(--glass-chosen);
    outline: 0.35vh solid var(--accent);
    outline-offset: -0.15vh;
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  li.focused {
    transform: scale(1.06);
  }

  li.focused::after {
    opacity: 1;
  }

  svg {
    width: 3vh;
    height: 3vh;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: square;
    stroke-linejoin: miter;
  }
</style>
