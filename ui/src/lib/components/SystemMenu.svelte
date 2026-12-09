<script lang="ts">
  import { fade } from "svelte/transition";
  import { onAction, type Action } from "../input";
  import { duration } from "../motion";
  import Hints from "./Hints.svelte";

  // The system menu, opened and closed with the controller's main button
  // (Xbox, PS, ...) or Home on the keyboard. Up/down choose, A runs, B closes.
  interface Props {
    onClose: () => void;
    onExit: () => void;
    onShutDown: () => void;
  }

  let { onClose, onExit, onShutDown }: Props = $props();

  // Line icons on a 24 grid: a door with an arrow leaving it, and the power sign.
  const options = [
    { label: "Exit avalon", icon: "M10 4H4v16h6M14.5 8l4 4-4 4M18.5 12H9", run: () => onExit() },
    { label: "Shut down computer", icon: "M12 3v8.5M6.5 6.5a8 8 0 1 0 11 0", run: () => onShutDown() },
  ];
  let index = $state(0);

  // Subscribed last, so the view underneath gets nothing while the menu is open.
  $effect(() => onAction(handle));

  function handle(action: Action) {
    switch (action) {
      case "up":
        index = Math.max(index - 1, 0);
        break;
      case "down":
        index = Math.min(index + 1, options.length - 1);
        break;
      case "confirm":
        options[index].run();
        break;
      case "back":
        onClose();
        break;
    }
  }
</script>

<div class="system" role="dialog" aria-label="System">
  <div class="veil" transition:fade={{ duration: duration.scene }}></div>
  <!-- Nothing around the bars may group them (no transform, opacity or z-index
       on the panel), or the cut-out letters would stop showing the scene. -->
  <div class="panel">
    <ul class="options">
      {#each options as option, i (option.label)}
        <li class:focused={i === index} transition:fade={{ duration: duration.scene }}>
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d={option.icon} /></svg>
          {option.label}
        </li>
      {/each}
    </ul>
    <div transition:fade={{ duration: duration.scene }}>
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
     scene show through the letters. The chosen one is solid and larger. */
  li {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 1.4vh;
    width: 48vh;
    white-space: nowrap;
    padding: 1.8vh 3vh;
    background: var(--accent);
    color: #000;
    font-size: 2.8vh;
    font-weight: 700;
    mix-blend-mode: screen;
    opacity: 0.35;
    transition:
      transform var(--motion-element) var(--ease-out),
      opacity var(--motion-element) var(--ease-out);
  }

  li.focused {
    opacity: 1;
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
