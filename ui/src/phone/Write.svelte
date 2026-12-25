<script lang="ts">
  import { untrack } from "svelte";
  import { say } from "../lib/lang";
  import type { Writing } from "../lib/phoneTalk";
  import Icon from "./Icon.svelte";
  import { ask } from "./line.svelte";

  // Something is written on the television: the phone's own keyboard writes it,
  // with all it can do (its languages, its corrections, its microphone). What
  // changes is told as letters taken off the end and those put after them.
  let { writing }: { writing: Writing } = $props();

  let field = $state<HTMLInputElement>();
  let text = $state(untrack(() => writing.text ?? ""));
  let sent = untrack(() => text);
  let turn = untrack(() => writing.turn);
  let wrote = 0;

  /** Written with a controller too, the television's text is the one that counts, once the phone rests. */
  const RESTS_MS = 1200;
  $effect(() => {
    const { text: theirs, turn: now } = writing;
    if (now !== turn) {
      turn = now;
      text = sent = theirs ?? "";
      return;
    }
    if (theirs === null) return;
    const settle = setTimeout(() => theirs !== sent && (text = sent = theirs), Math.max(RESTS_MS - (performance.now() - wrote), 0));
    return () => clearTimeout(settle);
  });
  $effect(() => field?.focus());

  function write() {
    wrote = performance.now();
    const [before, now] = [[...sent], [...text]];
    let same = 0;
    while (same < before.length && before[same] === now[same]) same++;
    if (same === before.length && same === now.length) return;
    ask({ ask: "write", erase: before.length - same, text: now.slice(same).join("") });
    sent = text;
  }

  function enter(event: SubmitEvent) {
    event.preventDefault();
    ask({ ask: "enter" });
  }
</script>

<form onsubmit={enter}>
  <label for="written">{writing.what}</label>
  <input id="written" bind:this={field} bind:value={text} oninput={write} placeholder={say.phone.writeHere} enterkeyhint="go" autocomplete="off" autocapitalize="off" spellcheck="false" />
  <p>{say.phone.fills}</p>
  <div class="keys">
    <button type="button" class="key" onclick={() => ask({ ask: "close" })}>{say.common.close}</button>
    {#if writing.text === null}
      <button type="button" class="key" aria-label={say.phone.erase} onclick={() => ask({ ask: "write", erase: 1, text: "" })} disabled={text !== ""}><Icon name="erase" /></button>
    {/if}
    <button class="key full">{writing.enter}</button>
  </div>
</form>

<style>
  form {
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  label {
    color: var(--dim);
  }

  input {
    width: 100%;
    height: 4rem;
    padding: 0 1.2rem;
    border: 0.15rem solid #fff;
    border-radius: 0;
    outline: none;
    background: rgb(255 255 255 / 0.05);
    color: inherit;
    caret-color: #4aa3ff;
    font: inherit;
    font-size: 1.5rem;
    user-select: text;
    -webkit-user-select: text;
  }

  input::placeholder {
    color: rgb(255 255 255 / 0.35);
  }

  p {
    color: var(--dim);
    font-size: 0.95rem;
    font-weight: 500;
    line-height: 1.5;
  }
</style>
