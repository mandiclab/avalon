<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { onAction } from "../input";
  import { say } from "../lang";
  import { duration } from "../motion";
  import Greeting from "./Greeting.svelte";

  // A game starting: the home screen has gone and only the scene shows, with
  // one line saying what is happening, until the game itself comes up in
  // front. Three dots after it fill in one by one and start again, softly, so
  // the wait is seen to be going on. Nothing reacts to input meanwhile but B,
  // which stops waiting.
  interface Props {
    onCancel: () => void;
  }

  let { onCancel }: Props = $props();

  $effect(() => onAction((action) => action === "back" && onCancel()));
</script>

<div class="starting" role="status" transition:fade={{ duration: duration.screen, easing: cubicOut }}>
  <div class="line">
    <Greeting line={say.game.starting} />
    <!-- Beside the words, not part of them: the words stay centred. -->
    <span class="dots" aria-hidden="true"><span>.</span><span>.</span><span>.</span></span>
  </div>
</div>

<style>
  .starting {
    position: fixed;
    inset: auto 0 16vh;
    display: grid;
    place-items: center;
    pointer-events: none;
  }

  .line {
    position: relative;
  }

  /* The same letters as the words, right after them (the words end in their letter spacing). */
  .dots {
    position: absolute;
    left: 100%;
    top: 0;
    font-size: 3vh;
    font-weight: 300;
    letter-spacing: 0.26em;
    white-space: nowrap;
    color: var(--accent);
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
  }

  .dots span {
    opacity: 0;
    animation: 2s var(--ease-in-out) infinite;
  }

  .dots span:nth-child(1) {
    animation-name: first;
  }

  .dots span:nth-child(2) {
    animation-name: second;
  }

  .dots span:nth-child(3) {
    animation-name: third;
  }

  /* One, two, three, a moment with all three, then they go together and it starts again. */
  @keyframes first {
    0%, 12% { opacity: 0; }
    22%, 86% { opacity: 1; }
    100% { opacity: 0; }
  }

  @keyframes second {
    0%, 32% { opacity: 0; }
    42%, 86% { opacity: 1; }
    100% { opacity: 0; }
  }

  @keyframes third {
    0%, 52% { opacity: 0; }
    62%, 86% { opacity: 1; }
    100% { opacity: 0; }
  }
</style>
