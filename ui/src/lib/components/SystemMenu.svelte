<script lang="ts">
  import { fade } from "svelte/transition";
  import { onAction, type Action } from "../input";
  import { duration, viewSwap } from "../motion";
  import Hints from "./Hints.svelte";

  // The system menu, opened and closed with the controller's main button
  // (Xbox, PS, ...) or Home on the keyboard. Up/down choose, A runs, B closes.
  interface Props {
    onClose: () => void;
    onExit: () => void;
    onShutDown: () => void;
  }

  let { onClose, onExit, onShutDown }: Props = $props();

  const options = [
    { label: "Exit avalon", run: () => onExit() },
    { label: "Shut down computer", run: () => onShutDown() },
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
  <div class="panel" in:viewSwap={{ leaving: false }} out:viewSwap={{ leaving: true }}>
    <ul class="options">
      {#each options as option, i (option.label)}
        <li class:focused={i === index}>{option.label}</li>
      {/each}
    </ul>
    <Hints
      hints={[
        { button: "confirm", label: "Select" },
        { button: "back", label: "Close" },
      ]}
    />
  </div>
</div>

<style>
  .system,
  .veil {
    position: fixed;
    inset: 0;
  }

  .system {
    z-index: 10;
    display: grid;
    place-items: center;
  }

  .veil {
    background: rgb(0 0 0 / 0.72);
  }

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
    gap: 1.2vh;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* Sharp white outline on the chosen option, as on the tiles. */
  li {
    padding: 1.6vh 4vh;
    font-size: 3.4vh;
    font-weight: 600;
    text-align: center;
    color: var(--text-dim);
    outline: 0.35vh solid transparent;
    transition:
      color var(--motion-micro) var(--ease-out),
      outline-color var(--motion-micro) var(--ease-out);
  }

  li.focused {
    color: var(--text);
    outline-color: var(--accent);
  }
</style>
