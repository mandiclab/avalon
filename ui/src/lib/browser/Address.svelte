<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import { duration, textRise } from "../motion";
  import Keyboard from "./Keyboard.svelte";
  import { erased, line, moved, typed } from "./line";
  import SiteIcon from "./SiteIcon.svelte";
  import { addressOf, hostOf, suggestions } from "./sites.svelte";

  // Where to go: what is written is searched for, or opened if it is an
  // address. Under it what the browser already knows like it; the D-pad goes
  // through those. The same on the browser's own page and over a web page.
  interface Props {
    /** Where the browser is now, shown until something is written. */
    current?: string;
    onGo: (url: string) => void;
    onClose: () => void;
  }

  let { current, onGo, onClose }: Props = $props();

  let written = $state(line());
  /** Which suggestion is chosen; -1: what is written. */
  let index = $state(-1);
  const known = $derived(suggestions(written.text));

  // Long text keeps the place it is written at in view.
  let shown = $state<HTMLElement>();
  let caret = $state<HTMLElement>();
  $effect(() => {
    void written;
    if (shown && caret) shown.scrollLeft = caret.offsetLeft - shown.offsetLeft - shown.clientWidth * 0.8;
  });

  function write(next: typeof written) {
    written = next;
    index = -1;
  }

  /** Through the suggestions, and at either end back to what is written. */
  function step(by: 1 | -1) {
    const next = index === -1 && by < 0 ? known.length - 1 : index + by;
    index = next < known.length ? next : -1;
    return index === -1 ? "nothing" : "suggestion";
  }

  function go() {
    if (index >= 0) return onGo(known[index].url);
    if (!written.text.trim()) return cue("bump");
    onGo(addressOf(written.text));
  }
</script>

<div class="veil" transition:fade={{ duration: duration.element, easing: cubicOut }}></div>
<div class="address" transition:fade={{ duration: duration.micro, easing: cubicOut }}>
  <div class="field" class:chosen={index === -1}>
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13zM15.3 15.3L21 21" /></svg>
    <p bind:this={shown}>
      {#if written.text}<span>{written.text.slice(0, written.at)}</span>{/if}<i bind:this={caret}></i>{#if written.text}<span>{written.text.slice(written.at)}</span>{:else}<span class="hint">{current ? hostOf(current) : "Search or type an address"}</span>{/if}
    </p>
  </div>
  <ul>
    {#each known as site, i (site.url)}
      <li class:focused={i === index} in:textRise>
        <span class="icon"><SiteIcon {site} /></span>
        <span class="title">{site.title || hostOf(site.url)}</span>
        <span class="host">{hostOf(site.url)}</span>
      </li>
    {/each}
  </ul>
</div>

<Keyboard
  enter="Go"
  typist={{
    type: (text) => write(typed(written, text)),
    erase: () => write(erased(written)),
    enter: go,
    move: (by) => (written = moved(written, by)),
    step,
    close: onClose,
  }}
/>

<style>
  .veil {
    position: fixed;
    z-index: 2;
    inset: 0;
    background: rgb(3 5 11 / 0.82);
  }

  .address {
    position: fixed;
    z-index: 2;
    top: 7vh;
    left: 50%;
    width: 108vh;
    margin-left: -54vh;
  }

  .field {
    display: flex;
    align-items: center;
    gap: 2vh;
    height: 8.4vh;
    padding: 0 2.6vh;
    background: rgb(22 27 44 / 0.96);
    outline: 0.35vh solid transparent;
    transition: outline-color var(--motion-micro) var(--ease-out);
  }

  .field.chosen {
    outline-color: var(--accent);
  }

  svg {
    flex: none;
    width: 3.4vh;
    height: 3.4vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.6;
  }

  p {
    display: flex;
    flex: 1;
    align-items: center;
    justify-content: flex-start;
    min-width: 0;
    margin: 0;
    overflow: hidden;
    font-size: 3vh;
    font-weight: 600;
    white-space: pre;
  }

  .hint {
    color: var(--text-dim);
    font-weight: 500;
  }

  i {
    flex: none;
    width: 0.25vh;
    height: 3.6vh;
    margin: 0 0.1vh;
    background: var(--accent);
    animation: blink 1.1s steps(1) infinite;
  }

  @keyframes blink {
    50% {
      opacity: 0;
    }
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: 0.6vh;
    margin: 1.2vh 0 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: 1.8vh;
    height: 5.4vh;
    padding: 0 2.4vh;
    background: rgb(22 27 44 / 0.75);
    font-size: 2vh;
    font-weight: 600;
    outline: 0.3vh solid transparent;
    outline-offset: -0.3vh;
    transition:
      background-color var(--motion-micro) var(--ease-out),
      outline-color var(--motion-micro) var(--ease-out);
  }

  li.focused {
    background: rgb(58 63 80 / 0.9);
    outline-color: var(--accent);
  }

  .icon {
    flex: none;
    width: 2.8vh;
    height: 2.8vh;
  }

  .title {
    flex: 1;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .host {
    font-size: 1.7vh;
    font-weight: 500;
    opacity: 0.6;
  }
</style>
