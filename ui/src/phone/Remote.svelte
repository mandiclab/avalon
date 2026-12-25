<script lang="ts">
  import { say } from "../lib/lang";
  import type { Seen } from "../lib/phoneTalk";
  import Icon from "./Icon.svelte";
  import { ask, tell } from "./line.svelte";
  import { buzz, hold, letGo, press, type Key } from "./pad";
  import Picture from "./Picture.svelte";

  // The shelves: what is chosen on the television, and a pad to swipe over. A
  // swipe is as many steps as the finger is long, and held at its end it goes
  // on by itself, as a held stick would; a tap opens.
  let { seen }: { seen: Seen } = $props();

  const page = $derived(seen.place === "main" ? seen.page : null);
  const home = $derived(seen.place === "game");

  /** How far a finger goes for the first step, and for each after it (px). */
  const FIRST = 26;
  const STEP = 54;
  /** Held still this long after a step, it goes on. */
  const HOLDS_MS = 420;
  const TAP_MS = 350;
  const TAP_PX = 9;

  let pad = $state<HTMLElement>();
  let light = $state<HTMLElement>();
  let touched = $state(false);
  let finger: { id: number; x: number; y: number; from: { x: number; y: number }; at: number; steps: number; moved: boolean } | null = null;
  let holding: { key: Key; timer: number } | null = null;

  function stopHolding() {
    if (!holding) return;
    clearTimeout(holding.timer);
    hold(holding.key, false);
    holding = null;
  }

  const follow = (event: PointerEvent) => {
    const { left, top } = pad!.getBoundingClientRect();
    if (light) light.style.transform = `translate(${event.clientX - left}px, ${event.clientY - top}px)`;
  };

  function down(event: PointerEvent) {
    if (finger) return;
    pad!.setPointerCapture(event.pointerId);
    finger = { id: event.pointerId, x: event.clientX, y: event.clientY, from: { x: event.clientX, y: event.clientY }, at: performance.now(), steps: 0, moved: false };
    touched = true;
    follow(event);
  }

  function move(event: PointerEvent) {
    if (event.pointerId !== finger?.id) return;
    follow(event);
    if (Math.hypot(event.clientX - finger.from.x, event.clientY - finger.from.y) > TAP_PX) finger.moved = true;
    const [x, y] = [event.clientX - finger.x, event.clientY - finger.y];
    const across = Math.abs(x) > Math.abs(y);
    const far = across ? x : y;
    if (Math.abs(far) < (finger.steps === 0 ? FIRST : STEP)) return;
    const key: Key = across ? (far > 0 ? "right" : "left") : far > 0 ? "down" : "up";
    finger.steps++;
    // From here again: a finger that turns a corner turns the cursor.
    finger.x = event.clientX;
    finger.y = event.clientY;
    stopHolding();
    press(key);
    buzz();
    holding = { key, timer: window.setTimeout(() => hold(key, true), HOLDS_MS) };
  }

  function up(event: PointerEvent) {
    if (event.pointerId !== finger?.id) return;
    const tapped = event.type === "pointerup" && !finger.moved && performance.now() - finger.at < TAP_MS;
    finger = null;
    touched = false;
    stopHolding();
    if (!tapped) return;
    press("a");
    buzz(14);
  }

  $effect(() => () => {
    if (holding) clearTimeout(holding.timer);
    letGo();
  });
</script>

{#if page}
  <div class="chosen">
    {#if page.cover}<Picture src={page.cover} class="cover" />{/if}
    <div>
      <h1>{page.title}</h1>
      {#if page.line}<p>{page.line}</p>{/if}
    </div>
    <button aria-label={say.phone.search} onclick={() => ask({ ask: "search" })}><Icon name="search" /></button>
  </div>
{/if}

<div class="pad" class:touched bind:this={pad} role="application" aria-label={say.phone.swipe} onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={up}>
  {#if page?.art}<Picture src={page.art} class="art" />{/if}
  <svg class="up" viewBox="0 0 24 24" aria-hidden="true"><path d="M5 15.500L12 9l7 6.500" /></svg>
  <svg class="down" viewBox="0 0 24 24" aria-hidden="true"><path d="M5 9l7 6.500L19 9" /></svg>
  <svg class="left" viewBox="0 0 24 24" aria-hidden="true"><path d="M15.500 5L9 12l6.500 7" /></svg>
  <svg class="right" viewBox="0 0 24 24" aria-hidden="true"><path d="M8.500 5L15 12l-6.500 7" /></svg>
  <span class="light" bind:this={light}><i></i></span>
  <p>{say.phone.swipe}</p>
</div>

<div class="keys">
  <button class="key" onclick={() => press("b")}><Icon name="back" />{say.common.back}</button>
  <button class="key" class:long={home} onclick={() => tell({ do: "home" })}>{#if !home}<Icon name="home" />{/if}{home ? say.phone.menu : say.phone.home}</button>
  <button class="key" aria-label={say.phone.options} onclick={() => press("menu")}><Icon name="options" /></button>
</div>

<style>
  .chosen {
    display: flex;
    flex: none;
    align-items: center;
    gap: 1rem;
    height: 4.2rem;
  }

  .chosen :global(.cover) {
    flex: none;
    width: 4.2rem;
    height: 4.2rem;
    object-fit: cover;
  }

  .chosen div {
    flex: 1;
    min-width: 0;
  }

  h1 {
    display: -webkit-box;
    overflow: hidden;
    font-size: 1.35rem;
    font-weight: 700;
    line-height: 1.2;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }

  .chosen p {
    margin-top: 0.2rem;
    color: var(--dim);
    font-weight: 500;
  }

  .chosen button {
    display: grid;
    flex: none;
    place-items: center;
    width: 2.8rem;
    height: 2.8rem;
    margin-right: -0.7rem;
  }

  .pad {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow: hidden;
    background: var(--plate);
    touch-action: none;
  }

  .pad::after {
    content: "";
    position: absolute;
    inset: 0;
    box-shadow: inset 0 0 0 1px var(--line);
    pointer-events: none;
  }

  /* Its colours, not the picture: that is on the television. */
  .pad :global(.art) {
    position: absolute;
    inset: -15%;
    width: 130%;
    height: 130%;
    object-fit: cover;
    filter: blur(2.2rem) brightness(0.62);
    pointer-events: none;
  }

  .pad svg {
    position: absolute;
    width: 2.4rem;
    height: 2.4rem;
    stroke-width: 1.3;
    opacity: 0.55;
  }

  .up {
    top: 1.6rem;
    left: calc(50% - 1.2rem);
  }

  .down {
    bottom: 4rem;
    left: calc(50% - 1.2rem);
  }

  .left {
    left: 1.2rem;
    top: calc(50% - 1.2rem);
  }

  .right {
    right: 1.2rem;
    top: calc(50% - 1.2rem);
  }

  .light {
    position: absolute;
    left: 0;
    top: 0;
  }

  .light i {
    display: block;
    width: 4.4rem;
    height: 4.4rem;
    margin: -2.2rem;
    border: 0.12rem solid #fff;
    border-radius: 50%;
    background: rgb(255 255 255 / 0.25);
    opacity: 0;
    transform: scale(0.6);
    transition:
      opacity var(--motion-element) var(--ease-out),
      transform var(--motion-element) var(--ease-out);
  }

  .touched .light i {
    opacity: 1;
    transform: none;
  }

  .pad p {
    position: absolute;
    inset: auto 1rem 1.3rem;
    font-size: 0.95rem;
    font-weight: 500;
    text-align: center;
    opacity: 0.8;
    pointer-events: none;
  }

  .long {
    flex: 1.6;
    font-size: 0.9rem;
  }
</style>
