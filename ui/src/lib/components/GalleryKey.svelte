<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import Field from "../browser/Field.svelte";
  import Keyboard from "../browser/Keyboard.svelte";
  import { erased, line, moved, typed } from "../browser/line";
  import { giveKey } from "../gallery.svelte";
  import { duration } from "../motion";

  // Where the user gives avalon their key for SteamGridDB: written, or pasted
  // (what was copied on the site). It is tried at once, and kept only if it is
  // good. Under the field are the way to the page where they get one, and the
  // way back with it: a controller has no Ctrl+V.
  interface Props {
    /** Opens the page the key is on. */
    onSite: () => void;
    onClose: () => void;
  }

  let { onSite, onClose }: Props = $props();

  let written = $state(line());
  /** Which of the ways under the field is chosen; -1: the field itself. */
  let way = $state(-1);
  const WAYS = [
    { label: "Open steamgriddb.com", does: "Open", icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c-5 5.5-5 12.5 0 18M12 3c5 5.5 5 12.5 0 18", run: () => onSite() },
    { label: "Paste what was copied", does: "Paste", icon: "M8 5H5v16h14V5h-3M8 3h8v4H8zM8.5 12h7M8.5 16h5", run: paste },
  ];
  let trying = $state(false);
  let wrong = $state<string | null>(null);

  function write(next: typeof written) {
    if (trying) return;
    written = next;
    wrong = null;
    way = -1;
  }

  async function paste() {
    const copied = (await navigator.clipboard.readText().catch(() => "")).trim();
    if (!copied) return cue("bump");
    cue("move");
    write(line(copied));
  }

  async function enter() {
    if (way >= 0) return WAYS[way].run();
    if (trying || !written.text.trim()) return cue("bump");
    trying = true;
    try {
      await giveKey(written.text);
      cue("add");
      onClose();
    } catch (cause) {
      cue("bump");
      wrong = String(cause);
    } finally {
      trying = false;
    }
  }
</script>

<div class="veil" transition:fade={{ duration: duration.element, easing: cubicOut }}></div>
<div class="ask" transition:fade={{ duration: duration.micro, easing: cubicOut }}>
  <h2>Your SteamGridDB key</h2>
  <p>Covers, backgrounds and logos made by players. The key is free: sign in on their site with Steam, open Preferences, then API, and copy it. It stays on this computer.</p>
  <Field {written} chosen={way === -1} hint="Write the key here, or paste it" />
  {#each WAYS as { label, icon }, i (label)}
    <div class="way" class:focused={way === i}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d={icon} /></svg>
      {label}
    </div>
  {/each}
  <p class="state" class:wrong aria-live="polite">{trying ? "Trying the key" : (wrong ?? "")}</p>
</div>

<Keyboard
  enter={WAYS[way]?.does ?? "Save"}
  typist={{
    type: (text) => write(typed(written, text.trim())),
    erase: () => write(erased(written)),
    enter,
    move: (by) => (written = moved(written, by)),
    // Round through the field and the ways under it.
    step: (by) => {
      way = ((way + 1 + by + WAYS.length + 1) % (WAYS.length + 1)) - 1;
      return way >= 0 ? "suggestion" : "nothing";
    },
    close: onClose,
  }}
/>

<style>
  .veil {
    position: fixed;
    z-index: 2;
    inset: 0;
    background: rgb(3 5 11 / 0.94);
  }

  .ask {
    position: fixed;
    z-index: 2;
    top: 6vh;
    left: 50%;
    width: 116vh;
    margin-left: -58vh;
  }

  h2 {
    margin: 0;
    font-size: 3.4vh;
    font-weight: 600;
  }

  p {
    margin: 1.2vh 0 2.6vh;
    font-size: 2vh;
    font-weight: 500;
    line-height: 1.5;
    color: rgb(244 244 245 / 0.78);
  }

  .way {
    display: flex;
    align-items: center;
    gap: 2vh;
    height: 6vh;
    margin-top: 0.8vh;
    padding: 0 2.6vh;
    background: rgb(22 27 44 / 0.75);
    font-size: 2.1vh;
    font-weight: 600;
    outline: 0.3vh solid transparent;
    transition:
      background-color var(--motion-micro) var(--ease-out),
      outline-color var(--motion-micro) var(--ease-out);
  }

  .way.focused {
    background: rgb(58 63 80 / 0.9);
    outline-color: var(--accent);
  }

  svg {
    width: 2.8vh;
    height: 2.8vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.4;
  }

  .state {
    margin: 2vh 0 0;
    font-weight: 600;
  }

  .state.wrong {
    color: var(--text);
  }
</style>
