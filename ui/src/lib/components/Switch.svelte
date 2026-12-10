<script lang="ts">
  import { untrack } from "svelte";

  // On or off, like a phone's switch: the one rounded thing in avalon. Flipping
  // it is one calm, weighty motion: the pill gives a touch under the press
  // while the knob glides across, lengthening slightly on the way.
  interface Props {
    on: boolean;
    /** The cursor is on it: a white ring around it. */
    chosen?: boolean;
    label?: string;
  }

  let { on, chosen = false, label = "On" }: Props = $props();

  // The motion only answers a change made while the switch is on screen,
  // never the state it was first drawn with. Two identical animations take
  // turns so every flip plays.
  let wasOn = untrack(() => on);
  let flips = $state(0);
  $effect(() => {
    if (on === wasOn) return;
    wasOn = on;
    flips += 1;
  });
</script>

<div
  class="pill"
  class:on
  class:chosen
  class:flip-a={flips % 2 === 1}
  class:flip-b={flips > 0 && flips % 2 === 0}
  role="switch"
  aria-checked={on}
  aria-label={label}
>
  <span class="fill"></span>
  <span class="knob"><span class="knob-body"></span></span>
</div>

<style>
  .pill {
    /* A size unit and two colours a place may change (a switch inside a white
       menu bar is smaller and drawn in black): --switch-unit, --switch-ink
       (ring, fill) and --switch-paper (the knob once on). */
    --u: var(--switch-unit, 1vh);
    --ink: var(--switch-ink, var(--accent));
    --paper: var(--switch-paper, #000);
    --travel: calc(3.4 * var(--u));
    --switch: 520ms;
    position: relative;
    flex: none;
    width: calc(7.2 * var(--u));
    height: calc(3.8 * var(--u));
    border-radius: 999px;
    box-shadow: inset 0 0 0 calc(0.3 * var(--u)) var(--ink);
    outline: calc(0.3 * var(--u)) solid transparent;
    outline-offset: calc(0.6 * var(--u));
    transition: outline-color var(--motion-micro) var(--ease-out);
  }

  .pill.chosen {
    outline-color: var(--ink);
  }

  /* Everything in the switch moves on one curve: a soft, decided start and
     a long, quiet landing. */
  .fill,
  .knob,
  .knob-body::after {
    transition-duration: var(--switch);
    transition-timing-function: cubic-bezier(0.65, 0, 0.35, 1);
  }

  .fill {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    background: var(--ink);
    opacity: 0;
    transition-property: opacity;
  }

  .pill.on .fill {
    opacity: 1;
  }

  .knob {
    position: absolute;
    top: calc(0.65 * var(--u));
    left: calc(0.65 * var(--u));
    width: calc(2.5 * var(--u));
    height: calc(2.5 * var(--u));
    transition-property: transform;
  }

  .pill.on .knob {
    transform: translateX(var(--travel));
  }

  .knob-body {
    position: absolute;
    inset: 0;
    border-radius: 999px;
    background: var(--ink);
  }

  /* The knob takes the paper colour (black) on the filled pill once it is on. */
  .knob-body::after {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: inherit;
    background: var(--paper);
    opacity: 0;
    transition-property: opacity;
  }

  .pill.on .knob-body::after {
    opacity: 1;
  }

  /* The pill gives a touch and the knob lengthens a little mid-way. */
  .pill.flip-a {
    animation: press-a var(--switch) cubic-bezier(0.65, 0, 0.35, 1);
  }

  .pill.flip-b {
    animation: press-b var(--switch) cubic-bezier(0.65, 0, 0.35, 1);
  }

  .pill.flip-a .knob-body {
    animation: stretch-a var(--switch) cubic-bezier(0.65, 0, 0.35, 1);
  }

  .pill.flip-b .knob-body {
    animation: stretch-b var(--switch) cubic-bezier(0.65, 0, 0.35, 1);
  }

  @keyframes press-a {
    40% {
      transform: scale(0.965);
    }
  }

  @keyframes press-b {
    40% {
      transform: scale(0.965);
    }
  }

  @keyframes stretch-a {
    50% {
      transform: scaleX(1.18);
    }
  }

  @keyframes stretch-b {
    50% {
      transform: scaleX(1.18);
    }
  }
</style>
