<script lang="ts">
  import { tick, untrack } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import type { Stick } from "../input";
  import { duration } from "../motion";
  import { page, type Mouse } from "./page";

  // avalon's cursor over a web page. It moves here at once, with every reading
  // of the stick; the page is told at most once for each picture it can draw.
  // Over it is avalon's own bar, whose buttons it presses itself; on a screen
  // that is all avalon's (the browser's own page) that is all there is.
  interface Props {
    /** How far down avalon's own goes, in vh. */
    bar: number;
    /** What of avalon's it is on: a button, or what has `data-point`. */
    pointed?: HTMLElement | null;
    /** Scrolling over avalon's own. */
    onScroll?: (byY: number) => void;
    /** Something of avalon's is open over the page. */
    hidden: boolean;
    /** Left alone this long (ms) it goes, so it is not over a film. */
    rest: number;
  }

  let { bar, pointed = $bindable(null), onScroll, hidden, rest }: Props = $props();

  /** Screen heights a second, the stick pushed all the way. */
  const SPEED = 1.15;
  const SCROLL_SPEED = 2.4;
  /** A finger across the whole touchpad, in screen heights; and two of them, scrolling. */
  const SLIDE = 1.5;
  const SLIDE_SCROLLS = 1.7;
  /** How long a tap is seen pressing. */
  const TAP_MS = 70;
  const TELL_MS = 15;
  /** Pressing, a hand is never still: what it moves this soon is no drag, nor is less than this far (vh). */
  const PRESSES_MS = 220;
  const DRAGS_VH = 1.8;
  /** Pushing the stick down leans it: the click is for where the cursor was this shortly before, if that is no further than this (vh). */
  const LEANS_MS = 90;
  const LEANS_VH = 1.8;
  /** Two presses this near each other, in time and place (vh), are a double click. */
  const DOUBLE_MS = 420;
  const DOUBLE_VH = 1.2;

  let element = $state<HTMLElement>();
  /** As the page would have it. */
  let shape = $state("arrow");
  /** It is over avalon's own. */
  let within = $state(false);
  const drawn = $derived(!within ? shape : pointed ? "link" : "arrow");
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
  /** Pressed over avalon's own: on this, if on anything. */
  let own: { target: HTMLElement | null; click: boolean } | null = null;
  /** Held, and not yet dragging: since when, and how far the hand has gone. */
  let pressing: { since: number; x: number; y: number } | null = null;
  /** Where it was a moment ago, the oldest first. */
  let trail: { at: number; x: number; y: number }[] = [];

  const vh = (far: number) => (innerHeight * far) / 100;
  const send = (mouse: Omit<Mouse, "x" | "y">) => page.mouse({ ...mouse, x: x * devicePixelRatio, y: y * devicePixelRatio });
  const place = () => `translate(${x}px, ${y}px)`;

  function wake() {
    awake = true;
    clearTimeout(sleeping);
    sleeping = window.setTimeout(() => (awake = held), rest);
  }

  /** Finds what of avalon's it is on. */
  function point() {
    within = y < vh(bar);
    const next = within && awake && !hidden ? (document.elementFromPoint(x, y)?.closest<HTMLElement>("button, [data-point]") ?? null) : null;
    if (next === pointed) return;
    pointed?.removeAttribute("data-pointed");
    next?.setAttribute("data-pointed", "");
    pointed = next;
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
    const now = performance.now();
    trail = [...trail.filter(({ at }) => now - at < LEANS_MS), { at: now, x, y }];
    x = Math.min(Math.max(toX, 0), innerWidth - 1);
    // What is dragged in the page stays in it.
    y = Math.min(Math.max(toY, held && !own ? vh(bar) : 0), innerHeight - 1);
    if (element) element.style.transform = place();
    wake();
    point();
    if (!within && !own) moved = true;
    tell();
  }

  /** By a stick or a finger: it goes on from where it is. */
  function go(byX: number, byY: number) {
    if (pressing) {
      pressing.x += byX;
      pressing.y += byY;
      if (performance.now() - pressing.since < PRESSES_MS || Math.hypot(pressing.x, pressing.y) < vh(DRAGS_VH)) return wake();
      // From where it was pressed, with no jump.
      pressing = null;
    }
    put(x + byX, y + byY);
  }

  export function scroll(byX: number, byY: number) {
    if (within) {
      onScroll?.(byY);
      // What is under it is now something else.
      return void tick().then(point);
    }
    scrolled = { x: scrolled.x + byX, y: scrolled.y + byY };
    tell();
  }

  /**
   * The right stick scrolls one way at a time: no thumb goes straight, and the
   * least lean to a side would catch on every shelf that goes across. Across it
   * has to be meant, and more so once it is going up or down.
   */
  const LEVEL = { up: 3, across: 0.9, none: 1.7 };
  let going: keyof typeof LEVEL = "none";
  function straight({ x, y }: Stick): Stick {
    if (!x && !y) going = "none";
    else going = Math.abs(x) > LEVEL[going] * Math.abs(y) ? "across" : "up";
    return going === "across" ? { x, y: 0 } : { x: 0, y };
  }

  /** From the sticks, at every reading: the left one moves it, the right one scrolls. */
  export function steer(left: Stick, right: Stick, seconds: number) {
    const reach = innerHeight * seconds;
    if (left.x || left.y) go(left.x * reach * SPEED, left.y * reach * SPEED);
    const scrolls = straight(right);
    if (scrolls.x || scrolls.y) scroll(scrolls.x * reach * SCROLL_SPEED, scrolls.y * reach * SCROLL_SPEED);
    else tell();
  }

  /** From the touchpad: one finger moves it, two take the page with them, a tap is a click. */
  export const touch = {
    slide: (byX: number, byY: number) => go(byX * innerHeight * SLIDE, byY * innerHeight * SLIDE),
    scroll: (byX: number, byY: number) => scroll(-byX * innerHeight * SLIDE_SCROLLS, -byY * innerHeight * SLIDE_SCROLLS),
    tap: () => {
      // The pad is being pressed already.
      if (held) return;
      press();
      setTimeout(release, TAP_MS);
    },
  };

  /** By the stick itself, by a real mouse, or by a button. */
  export function press(by: "stick" | "mouse" | "button" = "button") {
    if (held) return;
    const now = performance.now();
    const before = trail.find(({ at }) => now - at < LEANS_MS);
    if (by === "stick" && before && Math.hypot(x - before.x, y - before.y) < vh(LEANS_VH)) put(before.x, before.y);
    // A mouse is held still by the table.
    pressing = by === "mouse" ? null : { since: now, x: 0, y: 0 };
    const near = Math.hypot(x - last.x, y - last.y) < vh(DOUBLE_VH);
    clicks = near && now - last.at < DOUBLE_MS ? clicks + 1 : 1;
    last = { at: now, x, y };
    held = true;
    wake();
    point();
    if (within) {
      // A real mouse clicks by itself.
      own = { target: pointed, click: by !== "mouse" };
      return;
    }
    send({ kind: "move" });
    send({ kind: "press", held: true, clicks });
  }

  export function release() {
    if (!held) return;
    held = false;
    pressing = null;
    wake();
    if (own) {
      const { target, click } = own;
      own = null;
      if (click && target && target === pointed) target.click();
      return;
    }
    send({ kind: "release", clicks });
  }

  /** What the page says is under it. */
  export function look(next: string) {
    shape = next;
  }

  // Something opened over the page: what was held is let go.
  $effect(() => {
    if (hidden) untrack(release);
    else wake();
  });
  // Gone, or where the bar has gone: it is on nothing.
  $effect(() => {
    void [awake, hidden, bar];
    untrack(point);
  });
  $effect(() => () => {
    clearTimeout(sleeping);
    pointed?.removeAttribute("data-pointed");
  });
  $effect(() => {
    if (element) element.style.transform = place();
  });
</script>

{#if awake && !hidden}
  <div class="cursor" bind:this={element} transition:fade={{ duration: duration.micro, easing: cubicOut }}>
    <div class="give" class:held>
      <span class="pearl {drawn}"></span>
      <span class="bar {drawn}"></span>
    </div>
  </div>
{/if}

<style>
  /* It presses with its middle: a fingertip, not a point. */
  .cursor {
    position: fixed;
    top: 0;
    left: 0;
    pointer-events: none;
    will-change: transform;
  }

  /* Pressing, it gives a little. */
  .give {
    transition: transform var(--motion-micro) var(--ease-out);
  }

  .held {
    transform: scale(0.8);
  }

  /* White and softly rounded by the light. The dark rim and the shadow keep it
     seen on a white page too. Drawn as large as it ever is, so it stays sharp. */
  .pearl {
    position: absolute;
    top: -1.9vh;
    left: -1.9vh;
    width: 3.8vh;
    height: 3.8vh;
    border-radius: 50%;
    background: radial-gradient(circle at 38% 30%, #fff 35%, #dfe4ef);
    box-shadow:
      0 0 0 0.14vh rgb(8 11 22 / 0.36),
      0 0.5vh 1.5vh rgb(0 0 0 / 0.45);
    transform: scale(0.66);
    will-change: transform, opacity;
    transition:
      transform var(--motion-element) var(--ease-out),
      opacity var(--motion-micro) var(--ease-out);
  }

  /* On something that can be pressed it opens up, and what is under it is seen through. */
  .pearl.link {
    transform: scale(1);
    opacity: 0.78;
  }

  /* Over writing it draws together into a bar, thin enough to go between two letters. */
  .pearl.text {
    transform: scale(0.12);
    opacity: 0;
  }

  .bar {
    position: absolute;
    top: -1.6vh;
    left: -0.2vh;
    width: 0.4vh;
    height: 3.2vh;
    border-radius: 0.2vh;
    background: #fff;
    box-shadow:
      0 0 0 0.13vh rgb(8 11 22 / 0.45),
      0 0.3vh 1vh rgb(0 0 0 / 0.4);
    opacity: 0;
    transform: scaleY(0.4);
    transition:
      transform var(--motion-element) var(--ease-out),
      opacity var(--motion-micro) var(--ease-out);
  }

  .bar.text {
    opacity: 1;
    transform: none;
  }
</style>
