<script lang="ts">
  import { say } from "../lib/lang";
  import type { Seen } from "../lib/phoneTalk";
  import Icon from "./Icon.svelte";
  import { ask, tell } from "./line.svelte";
  import { buzz, letGo, press, scroll, slide, tap, touching } from "./pad";

  // A web page (or a game's launcher): the phone is a touchpad. One finger moves
  // the cursor, two take the page with them, a tap clicks.
  let { seen }: { seen: Seen } = $props();

  const site = $derived(seen.place === "browser" ? seen.page?.site : null);

  const TAP_MS = 250;
  const TAP_PX = 9;
  /** Slowly it goes less far than the finger, to be exact; quickly further. In px per ms. */
  const [SLOWEST, FASTEST] = [0.65, 2];
  const GAIN = 0.8;
  /** What two fingers threw goes on, and stops within about a second. */
  const FRICTION_MS = 320;

  let pad = $state<HTMLElement>();
  const fingers = new Map<number, { x: number; y: number }>();
  let began: { at: number; far: number; most: number } | null = null;
  let moved = 0;
  /** What the two went lately: where they were going as they were lifted. */
  let lately: { at: number; x: number; y: number }[] = [];
  const LATELY_MS = 90;
  let going = 0;

  const width = () => pad!.clientWidth;

  function down(event: PointerEvent) {
    pad!.setPointerCapture(event.pointerId);
    cancelAnimationFrame(going);
    fingers.set(event.pointerId, { x: event.clientX, y: event.clientY });
    began ??= { at: performance.now(), far: 0, most: 0 };
    began.most = Math.max(began.most, fingers.size);
    lately = [];
    moved = performance.now();
    touching(true);
  }

  function move(event: PointerEvent) {
    const finger = fingers.get(event.pointerId);
    if (!finger || !began) return;
    const now = performance.now();
    const ms = Math.max(now - moved, 1);
    const [x, y] = [event.clientX - finger.x, event.clientY - finger.y];
    fingers.set(event.pointerId, { x: event.clientX, y: event.clientY });
    began.far += Math.hypot(x, y);
    moved = now;
    if (fingers.size > 1) {
      // Each of them tells its own half.
      const [byX, byY] = [x / fingers.size, y / fingers.size];
      lately = [...lately.filter(({ at }) => now - at < LATELY_MS), { at: now, x: byX, y: byY }];
      return scroll(byX / width(), byY / width());
    }
    // What is left of two fingers going up does not move the cursor.
    if (began.most > 1 || (began.far < TAP_PX && now - began.at < TAP_MS)) return;
    const gain = Math.min(Math.max(SLOWEST + (Math.hypot(x, y) / ms) * GAIN, SLOWEST), FASTEST);
    slide((x * gain) / width(), (y * gain) / width());
  }

  function up(event: PointerEvent) {
    if (!fingers.delete(event.pointerId) || fingers.size > 0 || !began) return;
    const { at, far, most } = began;
    began = null;
    touching(false);
    if (event.type !== "pointerup") return;
    if (most === 1 && far < TAP_PX && performance.now() - at < TAP_MS) {
      tap();
      buzz(12);
    } else if (most > 1 && performance.now() - moved < 60) goOn();
  }

  function goOn() {
    let last = performance.now();
    let speed = { x: 0, y: 0 };
    for (const { at, x, y } of lately) if (last - at < LATELY_MS) speed = { x: speed.x + x / LATELY_MS, y: speed.y + y / LATELY_MS };
    const step = (now: number) => {
      const ms = now - last;
      last = now;
      const slows = Math.exp(-ms / FRICTION_MS);
      speed = { x: speed.x * slows, y: speed.y * slows };
      if (Math.hypot(speed.x, speed.y) < 0.02) return;
      scroll((speed.x * ms) / width(), (speed.y * ms) / width());
      going = requestAnimationFrame(step);
    };
    going = requestAnimationFrame(step);
  }

  $effect(() => () => {
    cancelAnimationFrame(going);
    letGo();
  });
</script>

{#if site}
  <button class="row" onclick={() => ask({ ask: "search" })}><Icon name={site.safe ? "lock" : "globe"} /><span>{site.host}</span></button>
{/if}

<div class="pad" bind:this={pad} role="application" aria-label={say.phone.fingers} onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={up}>
  <p>{say.phone.fingers}</p>
</div>

<div class="keys">
  {#if site}
    <button class="key" aria-label={say.common.back} onclick={() => ask({ ask: "back" })}><Icon name="left" /></button>
    <button class="key" aria-label={say.browser.forward} disabled={!site.forward} onclick={() => ask({ ask: "forward" })}><Icon name="right" /></button>
    <button class="key" aria-label={say.browser.reload} onclick={() => ask({ ask: "reload" })}><Icon name="reload" /></button>
    <button class="key" aria-label={say.keyboard.name} onclick={() => ask({ ask: "keyboard" })}><Icon name="keyboard" /></button>
  {:else}
    <button class="key" onclick={() => press("b")}><Icon name="back" />{say.common.back}</button>
    <button class="key" onclick={() => tell({ do: "home" })}>{say.phone.menu}</button>
  {/if}
</div>

<style>
  .pad {
    position: relative;
    flex: 1;
    min-height: 0;
    background: rgb(255 255 255 / 0.05);
    box-shadow: inset 0 0 0 1px var(--line);
    touch-action: none;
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
</style>
