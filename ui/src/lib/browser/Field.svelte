<script lang="ts">
  import type { Line } from "./line";

  // Where what the keyboard writes is seen, with its cursor.
  interface Props {
    written: Line;
    /** Enter does what is written, not one of those under it. */
    chosen: boolean;
    /** Said while nothing is written. */
    hint: string;
    /** Not for looking anything up: without the glass. */
    plain?: boolean;
  }

  let { written, chosen, hint, plain = false }: Props = $props();

  // Long text keeps the place it is written at in view.
  let shown = $state<HTMLElement>();
  let caret = $state<HTMLElement>();
  $effect(() => {
    void written;
    if (shown && caret) shown.scrollLeft = caret.offsetLeft - shown.offsetLeft - shown.clientWidth * 0.8;
  });
</script>

<div class="field" class:chosen>
  {#if !plain}<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13zM15.3 15.3L21 21" /></svg>{/if}
  <p bind:this={shown}>
    {#if written.text}<span>{written.text.slice(0, written.at)}</span>{/if}<i bind:this={caret}></i>{#if written.text}<span>{written.text.slice(written.at)}</span>{:else}<span class="hint">{hint}</span>{/if}
  </p>
</div>

<style>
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
</style>
