<script lang="ts">
  import { cue } from "../audio";
  import { onAction, type Action } from "../input";
  import { KIND, KINDS } from "./kinds";
  import type { Kind } from "./library.svelte";

  // Media before there is anything in it: what it can hold, and a folder to
  // choose for each.
  let { covered, onAdd, onBack }: { covered: boolean; onAdd: (kind: Kind) => void; onBack: () => void } = $props();

  let at = $state(0);

  $effect(() => {
    if (!covered) return onAction(handle);
  });

  function handle(action: Action) {
    switch (action) {
      case "left":
      case "right": {
        const next = at + (action === "left" ? -1 : 1);
        if (!KINDS[next]) return cue("bump");
        at = next;
        return;
      }
      case "confirm":
        cue("enter");
        return onAdd(KINDS[at]);
      case "back":
        return onBack();
      default:
        cue("bump");
    }
  }
</script>

<div class="welcome">
  <h2>What would you like to have here?</h2>
  <p>Choose a folder. Media shows only what is in the folders you add, and changes nothing in them.</p>
  <ul>
    {#each KINDS as kind, i (kind)}
      <li class:focused={i === at}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d={KIND[kind].icon} /></svg>
        <span class="name">{KIND[kind].name}</span>
        <span class="about">{KIND[kind].about}</span>
      </li>
    {/each}
  </ul>
</div>

<style>
  .welcome {
    position: fixed;
    inset: 6vh var(--edge) 0;
    display: grid;
    place-content: center;
    justify-items: center;
    text-align: center;
  }

  h2,
  p {
    margin: 0;
  }

  h2 {
    font-size: 4.6vh;
    font-weight: 600;
  }

  p {
    margin-top: 1.6vh;
    font-size: 2.2vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.72);
  }

  ul {
    display: flex;
    gap: 2.4vh;
    margin: 6vh 0 0;
    padding: 0;
    list-style: none;
  }

  li {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    width: 32vh;
    height: 36vh;
    padding: 6vh 3vh 0;
    background: rgb(255 255 255 / 0.06);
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

  .focused {
    transform: scale(1.05);
  }

  .focused::after {
    opacity: 1;
  }

  svg {
    width: 9vh;
    height: 9vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1;
  }

  .name {
    margin-top: 3.4vh;
    font-size: 2.8vh;
    font-weight: 700;
  }

  .about {
    margin-top: 1.2vh;
    font-size: 2vh;
    font-weight: 500;
    line-height: 1.4;
    color: rgb(244 244 245 / 0.72);
  }
</style>
