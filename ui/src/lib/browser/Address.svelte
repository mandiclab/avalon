<script lang="ts">
  import { cue } from "../audio";
  import { say } from "../lang";
  import { surface, textRise } from "../motion";
  import Field from "./Field.svelte";
  import Keyboard from "./Keyboard.svelte";
  import { erased, line, moved, typed } from "./line";
  import SiteIcon from "./SiteIcon.svelte";
  import { addressOf, hostOf, searchOn, suggestions } from "./sites.svelte";

  // Where to go: what is written is searched for, or opened if it is an
  // address. Under it what the browser already knows like it; the D-pad goes
  // through those. The same on the browser's own page and over a web page. With
  // `within` it searches that site alone, for one that has no search of its own.
  interface Props {
    /** An address of the site to search. */
    within?: string;
    /** Where the browser is now, shown until something is written. */
    current?: string;
    onGo: (url: string) => void;
    onClose: () => void;
  }

  let { within, current, onGo, onClose }: Props = $props();

  let written = $state(line());
  /** Which suggestion is chosen; -1: what is written. */
  let index = $state(-1);
  const known = $derived(within ? [] : suggestions(written.text));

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
    onGo(within ? searchOn(within, written.text) : addressOf(written.text));
  }
</script>

<div class="veil" transition:surface={{ by: "0px" }}></div>
<div class="address" transition:surface={{ by: "3vh" }}>
  <Field {written} chosen={index === -1} hint={within ? say.browser.searchOn(hostOf(within)) : current ? hostOf(current) : say.browser.hint} />
  <ul>
    {#each known as site, i (site.url)}
      <li data-spot="suggestion {i}" class:focused={i === index} in:textRise>
        <span class="icon"><SiteIcon {site} /></span>
        <span class="title">{site.title || hostOf(site.url)}</span>
        <span class="host">{hostOf(site.url)}</span>
      </li>
    {/each}
  </ul>
</div>

<Keyboard
  enter={within ? say.places.search : say.browser.go}
  suggests={!within}
  what={within ? say.browser.searchOn(hostOf(within)) : say.browser.hint}
  text={written.text}
  typist={{
    type: (text) => write(typed(written, text)),
    erase: () => write(erased(written)),
    enter: go,
    move: (by) => (written = moved(written, by)),
    step,
    point: (at) => (index = at),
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
