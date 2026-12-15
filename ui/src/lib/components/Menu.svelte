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
  import { duration } from "../motion";
  import Hints from "./Hints.svelte";

  // A menu over everything: the system menu (the controller's main button) and
  // a game's options. The scene darkens; each option is a white bar with its
  // icon and words cut out of it. Up/down choose, A runs, B closes.
  interface Props {
    /** Shown above the options (e.g. the game's name). */
    title?: string;
    options: MenuOption[];
    /** The option the cursor starts on. */
    start?: number;
    onClose: () => void;
  }

  let { title, options, start = 0, onClose }: Props = $props();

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
  $effect(() => onAction(handle));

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

<div class="system" role="dialog" aria-label={title ?? "Menu"}>
  <div class="veil" transition:fade={veil}></div>
  <!-- Nothing around the bars may group them (no transform, opacity or z-index
       on the panel), or the cut-out letters would stop showing the scene. -->
  <div class="panel">
    <!-- A menu opened from this one fades over it, in the same place. -->
    <div class="lists">
      {#key title}
        <div class="list">
          {#if title}
            <h2 transition:fade|global={quick}>{title}</h2>
          {/if}
          <ul class="options">
            {#each options as option, i (i)}
              <li class:focused={i === index} transition:fade|global={quick}>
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
          { button: "confirm", label: "Select" },
          { button: "back", label: "Close" },
        ]}
      />
    </div>
  </div>
</div>

<style>
  /* Absolute, not fixed and without z-index: a fixed or stacked box would
     isolate the bars from the scene behind (it is last in the page, so on top). */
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

  /* Relative (no z-index): drawn above the veil without becoming a group. */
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

  .options {
    display: flex;
    flex-direction: column;
    gap: 2.4vh;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* Each option is a white bar with its icon and text cut out of it, like the
     button glyphs: black on white, screened onto the darkened scene, lets the
     scene show through the letters. The chosen one is larger. */
  li {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 1.4vh;
    /* All as wide as the widest of them (a game's whole name fits). */
    min-width: 48vh;
    white-space: nowrap;
    padding: 1.8vh 3vh;
    background: var(--accent);
    color: #000;
    font-size: 2.8vh;
    font-weight: 700;
    mix-blend-mode: screen;
    transition: transform var(--motion-element) var(--ease-out);
  }

  li.focused {
    transform: scale(1.1);
  }

  svg {
    width: 3vh;
    height: 3vh;
    fill: none;
    stroke: #000;
    stroke-width: 1.8;
    stroke-linecap: square;
    stroke-linejoin: miter;
  }
</style>
