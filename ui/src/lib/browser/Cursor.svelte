<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import type { Stick } from "../input";
  import { duration } from "../motion";
  import { page, type Mouse } from "./page";

  // avalon's cursor over a web page. It moves here at once, with every reading
  // of the stick; the page is told at most once for each picture it can draw.
  interface Props {
    /** Where the page begins, in vh. */
    top: number;
    /** Something of avalon's is open over the page. */
    hidden: boolean;
    /** Left alone this long (ms) it goes, so it is not over a film. */
    rest: number;
  }

  let { top, hidden, rest }: Props = $props();

  /** Screen heights a second, the stick pushed all the way. */
  const SPEED = 1.15;
  const SCROLL_SPEED = 2.4;
  const TELL_MS = 15;
  /** Two presses this near each other, in time and place (vh), are a double click. */
  const DOUBLE_MS = 420;
  const DOUBLE_VH = 1.2;

  let element = $state<HTMLElement>();
  let shape = $state("arrow");
  let awake = $state(false);
  let held = $state(false);
  let x = innerWidth / 2;
  let y = innerHeight / 2;
  let clicks = 0;
  let last = { at: -Infinity, x: 0, y: 0 };
  let scrolled = { x: 0, y: 0 };
  let moved = false;
  let told = 0;
  let sleeping = 0;

  const send = (mouse: Omit<Mouse, "x" | "y">) => page.mouse({ ...mouse, x: x * devicePixelRatio, y: y * devicePixelRatio });
  const place = () => `translate(${x}px, ${y}px)`;

  function wake() {
    awake = true;
    clearTimeout(sleeping);
    sleeping = window.setTimeout(() => (awake = held), rest);
  }

  /** What has changed since the page was last told. */
  function tell() {
    const now = performance.now();
    const scrolls = scrolled.x !== 0 || scrolled.y !== 0;
    if (!(moved || scrolls) || now - told < TELL_MS) return;
    told = now;
    if (moved) send({ kind: "move", held });
    if (scrolls) send({ kind: "scroll", held, scrollX: scrolled.x * devicePixelRatio, scrollY: scrolled.y * devicePixelRatio });
    moved = false;
    scrolled = { x: 0, y: 0 };
  }

  export function put(toX: number, toY: number) {
    x = Math.min(Math.max(toX, 0), innerWidth - 1);
    y = Math.min(Math.max(toY, (innerHeight * top) / 100), innerHeight - 1);
    if (element) element.style.transform = place();
    moved = true;
    wake();
    tell();
  }

  export function scroll(byX: number, byY: number) {
    scrolled = { x: scrolled.x + byX, y: scrolled.y + byY };
    tell();
  }

  /** From the sticks, at every reading: the left one moves it, the right one scrolls. */
  export function steer(left: Stick, right: Stick, seconds: number) {
    const reach = innerHeight * seconds;
    if (left.x || left.y) put(x + left.x * reach * SPEED, y + left.y * reach * SPEED);
    if (right.x || right.y) scroll(right.x * reach * SCROLL_SPEED, right.y * reach * SCROLL_SPEED);
    else tell();
  }

  export function press() {
    // Asleep it was not seen: the first press only shows where it is.
    if (!awake) return wake();
    const now = performance.now();
    const near = Math.hypot(x - last.x, y - last.y) < (innerHeight * DOUBLE_VH) / 100;
    clicks = near && now - last.at < DOUBLE_MS ? clicks + 1 : 1;
    last = { at: now, x, y };
    held = true;
    wake();
    send({ kind: "move" });
    send({ kind: "press", held: true, clicks });
  }

  export function release() {
    if (!held) return;
    held = false;
    wake();
    send({ kind: "release", clicks });
  }

  /** What the page says is under it. */
  export function look(next: string) {
    shape = next;
  }

  // Something opened over the page: what was held is let go.
  $effect(() => {
    if (hidden) release();
    else wake();
  });
  $effect(() => () => clearTimeout(sleeping));
  $effect(() => {
    if (element) element.style.transform = place();
  });
</script>

{#if awake && !hidden}
  <div class="cursor" bind:this={element} transition:fade={{ duration: duration.micro, easing: cubicOut }}>
    <svg class={shape} class:held viewBox="0 0 24 24" aria-hidden="true">
      {#if shape === "text"}
        <path d="M-1.4 -10h2.8v20h-2.8z" />
      {:else}
        <!-- Sharp, its point at the very place it presses. -->
        <path d="M0 0v18.5l5-4.3h7.6z" />
      {/if}
    </svg>
  </div>
{/if}

<style>
  .cursor {
    position: fixed;
    top: 0;
    left: 0;
    pointer-events: none;
    will-change: transform;
  }

  svg {
    display: block;
    width: 4.2vh;
    height: 4.2vh;
    overflow: visible;
    fill: #fff;
    stroke: #0a0d18;
    stroke-width: 1.3;
    stroke-linejoin: miter;
    transform-origin: 0 0;
    transition: transform var(--motion-micro) var(--ease-out);
  }

  /* On something that can be pressed it grows; pressing, it gives a little. */
  .link {
    transform: scale(1.22);
  }

  .held {
    transform: scale(0.9);
  }
</style>
